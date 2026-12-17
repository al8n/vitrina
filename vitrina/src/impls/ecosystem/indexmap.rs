//! `IndexMap` and `IndexSet`, of `indexmap` 2 (feature `indexmap_2`): viewed as `&Self`, with
//! every role `const`, as `HashMap` and `HashSet` are.

use indexmap_2::{IndexMap, IndexSet};

ref_types!([K, V, S] IndexMap<K, V, S>, [T, S] IndexSet<T, S>);
