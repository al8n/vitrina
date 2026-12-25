//! Compile-fail UI checks for allocator-parameterized fields under `allocator_api`.
//!
//! Runs `cargo check` over each file in `tests/ui_allocator_api/fail/*.rs`, verifies that every
//! case fails to compile, and compares its normalized diagnostics against the sibling `.stderr`
//! snapshot. Normalizing away optional `$RUST` source excerpts keeps snapshots identical whether
//! or not the host toolchain has the `rust-src` component installed (and across Rust 1.100 and
//! newer stable releases). Set `VITRINA_BLESS=1` to update snapshots.

use std::{
  collections::BTreeMap,
  env, fs,
  path::{Path, PathBuf},
  process::Command,
};

use serde_json::Value;

#[test]
fn allocator_api_ui() {
  // `coverage.yml` runs on nightly whose diagnostic phrasing can drift from stable.
  if env::var_os("CARGO_LLVM_COV").is_some() {
    return;
  }

  let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
  let workspace_root = manifest_dir
    .parent()
    .expect("vitrina manifest sits inside the workspace root");
  let fail_dir = manifest_dir.join("tests/ui_allocator_api/fail");

  let mut cases: Vec<(String, PathBuf)> = fs::read_dir(&fail_dir)
    .unwrap_or_else(|e| panic!("failed to read {}: {e}", fail_dir.display()))
    .filter_map(|entry| {
      let path = entry.ok()?.path();
      if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
        let stem = path.file_stem()?.to_str()?.to_owned();
        Some((stem, path))
      } else {
        None
      }
    })
    .collect();
  cases.sort_by(|a, b| a.0.cmp(&b.0));
  assert!(
    !cases.is_empty(),
    "no compile-fail cases found under {}",
    fail_dir.display()
  );

  let base_target = env::var_os("CARGO_TARGET_DIR")
    .map(PathBuf::from)
    .unwrap_or_else(|| workspace_root.join("target"));
  let scratch_dir = base_target.join("tests/allocator-api-ui");
  let scratch_target = scratch_dir.join("target");
  fs::create_dir_all(&scratch_dir).expect("create UI scratch dir");

  let manifest_path_json =
    serde_json::to_string(&manifest_dir.to_string_lossy().replace('\\', "/"))
      .expect("serialize manifest path");
  let mut cargo_toml = format!(
    "[workspace]\n\n\
     [package]\n\
     name = \"vitrina-allocator-api-ui\"\n\
     version = \"0.0.0\"\n\
     edition = \"2024\"\n\
     publish = false\n\n\
     [dependencies]\n\
     vitrina = {{ path = {manifest_path_json}, default-features = false, features = [\"std\", \"derive\", \"allocator_api\"] }}\n"
  );
  for (name, path) in &cases {
    let path_json = serde_json::to_string(&path.to_string_lossy().replace('\\', "/"))
      .expect("serialize case path");
    cargo_toml.push_str(&format!(
      "\n[[bin]]\nname = \"{name}\"\npath = {path_json}\n"
    ));
  }
  let scratch_manifest = scratch_dir.join("Cargo.toml");
  if fs::read_to_string(&scratch_manifest).ok().as_deref() != Some(cargo_toml.as_str()) {
    fs::write(&scratch_manifest, cargo_toml).expect("write UI scratch Cargo.toml");
  }

  let workspace_lock = workspace_root.join("Cargo.lock");
  let scratch_lock = scratch_dir.join("Cargo.lock");
  if workspace_lock.exists() {
    let _ = fs::copy(&workspace_lock, &scratch_lock);
  }

  let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
  // Clean only the tiny synthetic package so cached errors are always re-emitted cleanly.
  let _ = Command::new(&cargo)
    .current_dir(&scratch_dir)
    .env("CARGO_TARGET_DIR", &scratch_target)
    .env_remove("RUSTFLAGS")
    .env_remove("CARGO_ENCODED_RUSTFLAGS")
    .args([
      "clean",
      "--package",
      "vitrina-allocator-api-ui",
      "--offline",
    ])
    .output();

  let output = Command::new(&cargo)
    .current_dir(&scratch_dir)
    .env("CARGO_TARGET_DIR", &scratch_target)
    .env("CARGO_INCREMENTAL", "0")
    .env_remove("RUSTFLAGS")
    .env_remove("CARGO_ENCODED_RUSTFLAGS")
    .args([
      "check",
      "--offline",
      "--bins",
      "--keep-going",
      "--quiet",
      "--color=never",
      "--message-format=json",
      "--config=build.rustflags=[\"--diagnostic-width=140\"]",
    ])
    .output()
    .expect("run cargo check for allocator_api UI tests");

  let stdout = String::from_utf8_lossy(&output.stdout);
  let stderr_raw = String::from_utf8_lossy(&output.stderr);

  let mut collected: BTreeMap<String, Vec<String>> = BTreeMap::new();
  for line in stdout.lines() {
    let Ok(val) = serde_json::from_str::<Value>(line) else {
      continue;
    };
    if val.get("reason").and_then(Value::as_str) != Some("compiler-message") {
      continue;
    }
    let Some(target_name) = val
      .get("target")
      .and_then(|t| t.get("name"))
      .and_then(Value::as_str)
    else {
      continue;
    };
    let Some(msg) = val.get("message") else {
      continue;
    };
    if msg.get("level").and_then(Value::as_str) != Some("error") {
      continue;
    }
    let Some(rendered) = msg.get("rendered").and_then(Value::as_str) else {
      continue;
    };
    // Skip summary errors like `aborting due to N previous errors`.
    let has_code = msg.get("code").is_some_and(|c| !c.is_null());
    if !has_code
      && (rendered.starts_with("error: aborting due to")
        || rendered.starts_with("error: could not compile"))
    {
      continue;
    }
    collected
      .entry(target_name.to_owned())
      .or_default()
      .push(rendered.to_owned());
  }

  let bless = env::var_os("VITRINA_BLESS").is_some();
  let mut failures = Vec::new();
  for (name, path) in &cases {
    let Some(errors) = collected.get(name) else {
      failures.push(format!(
        "{name}: expected compile failure, but no error diagnostic was emitted\ncargo stderr:\n{stderr_raw}"
      ));
      continue;
    };
    let combined = errors
      .iter()
      .map(|e| normalize(e, &manifest_dir))
      .collect::<Vec<_>>()
      .join("\n\n");
    let actual = format!("{}\n", combined.trim_end());
    let stderr_path = path.with_extension("stderr");
    if bless {
      fs::write(&stderr_path, &actual).expect("write .stderr snapshot");
    } else {
      let expected = fs::read_to_string(&stderr_path).unwrap_or_else(|_| {
        panic!(
          "missing snapshot {}; run with VITRINA_BLESS=1",
          stderr_path.display()
        )
      });
      let expected = expected.replace("\r\n", "\n");
      if actual != expected {
        failures.push(format!(
          "{name}: diagnostic mismatch against {}\n--- expected ---\n{expected}\n--- actual ---\n{actual}",
          stderr_path.display()
        ));
      }
    }
  }

  assert!(
    failures.is_empty(),
    "allocator_api UI failures:\n\n{}",
    failures.join("\n\n")
  );
}

fn normalize(rendered: &str, manifest_dir: &Path) -> String {
  let manifest_prefix = format!("{}/", manifest_dir.to_string_lossy().replace('\\', "/"));
  let raw = rendered.replace("\r\n", "\n");
  let lines: Vec<&str> = raw.lines().collect();
  let mut out: Vec<String> = Vec::with_capacity(lines.len());
  let mut i = 0;

  while i < lines.len() {
    let line = lines[i].trim_end();
    if let Some(arrow_pos) = line.find("--> ") {
      let prefix = &line[..arrow_pos + 4];
      let rest = line[arrow_pos + 4..].replace('\\', "/");
      if let Some(rel) = rest.strip_prefix(&manifest_prefix) {
        out.push(format!("{prefix}{rel}"));
        i += 1;
        continue;
      }
      if let Some(pos) = rest.find("tests/ui_allocator_api/fail/") {
        out.push(format!("{prefix}{}", &rest[pos..]));
        i += 1;
        continue;
      }
      if let Some(rust_rel) = strip_rust_lib_prefix(&rest) {
        let file_only = strip_line_col(rust_rel);
        out.push(format!("{prefix}$RUST/{file_only}"));
        i += 1;
        // Drop the optional source snippet block that rustc prints only when `rust-src` is
        // installed (`   |`, `   | <source>`, `   | ^^^...`).
        while i < lines.len() {
          let next = lines[i].trim_start();
          let is_gutter = next.starts_with('|')
            || next.split_once(' ').is_some_and(|(num, tail)| {
              !num.is_empty()
                && num.bytes().all(|b| b.is_ascii_digit())
                && tail.trim_start().starts_with('|')
            });
          if is_gutter {
            i += 1;
          } else {
            break;
          }
        }
        continue;
      }
      out.push(format!("{prefix}{rest}"));
      i += 1;
      continue;
    }
    if line.starts_with("For more information about this error") {
      i += 1;
      continue;
    }
    let trimmed = line.trim_start();
    if trimmed.starts_with("= note: the full name for the type has been written to ")
      || trimmed == "= note: consider using `--verbose` to print the full type name to the console"
    {
      i += 1;
      continue;
    }
    out.push(line.to_owned());
    i += 1;
  }

  unindent(&mut out);
  out.join("\n").trim_end().to_owned()
}

/// Removes extra gutter padding that rustc adds when an omitted `$RUST` snippet had a wider line
/// number than any line in the test file itself.
fn unindent(lines: &mut [String]) {
  let min_pad = lines
    .iter()
    .filter_map(|line| {
      let lead = line.len() - line.trim_start_matches(' ').len();
      let rest = &line[lead..];
      let (num, tail) = rest.split_once(' ')?;
      if !num.is_empty() && num.bytes().all(|b| b.is_ascii_digit()) && tail.starts_with('|') {
        Some(lead)
      } else {
        None
      }
    })
    .min()
    .unwrap_or(0);
  if min_pad == 0 {
    return;
  }
  for line in lines.iter_mut() {
    let lead = line.len() - line.trim_start_matches(' ').len();
    if lead >= min_pad {
      let rest = &line[lead..];
      if rest.starts_with("--> ")
        || rest.starts_with('|')
        || rest.starts_with("= ")
        || rest.split_once(' ').is_some_and(|(num, tail)| {
          !num.is_empty() && num.bytes().all(|b| b.is_ascii_digit()) && tail.starts_with('|')
        })
      {
        line.drain(..min_pad);
      }
    }
  }
}

fn strip_rust_lib_prefix(path: &str) -> Option<&str> {
  if let Some(pos) = path.find("/rustlib/src/rust/library/") {
    return Some(&path[pos + "/rustlib/src/rust/library/".len()..]);
  }
  if let Some(rest) = path.strip_prefix("/rustc/")
    && let Some((hash, tail)) = rest.split_once("/library/")
    && hash.len() == 40
    && hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
  {
    return Some(tail);
  }
  None
}

fn strip_line_col(path: &str) -> &str {
  let mut parts = path.rsplitn(3, ':');
  if let (Some(col), Some(line), Some(head)) = (parts.next(), parts.next(), parts.next())
    && !line.is_empty()
    && line.bytes().all(|b| b.is_ascii_digit())
    && !col.is_empty()
    && col.bytes().all(|b| b.is_ascii_digit())
  {
    return head;
  }
  path
}
