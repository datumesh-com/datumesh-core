# Public API changes, datumesh-core 0.3.10 to 0.3.12

Generated with `cargo public-api -p datumesh-core diff 0.3.10` and `cargo public-api -p datumesh-core --all-features diff 0.3.10`
(cargo-public-api 0.52.0, in the `datumesh-core-nightly-tools` image). **No item was removed or changed.** Added, default
features (the snapshot `public-api.txt`, `cargo public-api -ss`; the all-features snapshot adds the same 36 lines):

```
pub datumesh_core::DescribeKind::Catalog
pub datumesh_core::KeyNormalisation::LabelFold
pub datumesh_core::ResolutionKind::Chain
pub datumesh_core::ArgExtras::default_literal: core::option::Option<alloc::string::String>
#[non_exhaustive] pub struct datumesh_core::DescribeExtension
pub datumesh_core::DescribeExtension::fn_hash: alloc::string::String
pub datumesh_core::DescribeExtension::function: alloc::string::String
pub datumesh_core::DescribeExtension::publisher: alloc::string::String
impl core::clone::Clone for datumesh_core::DescribeExtension
pub fn datumesh_core::DescribeExtension::clone(&self) -> Self
impl core::cmp::Eq for datumesh_core::DescribeExtension
impl core::cmp::PartialEq for datumesh_core::DescribeExtension
pub fn datumesh_core::DescribeExtension::eq(&self, &Self) -> bool
impl core::fmt::Debug for datumesh_core::DescribeExtension
pub fn datumesh_core::DescribeExtension::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
impl core::hash::Hash for datumesh_core::DescribeExtension
pub fn datumesh_core::DescribeExtension::hash<__H: core::hash::Hasher>(&self, &mut __H)
impl core::marker::StructuralPartialEq for datumesh_core::DescribeExtension
pub datumesh_core::Described::extensions: alloc::vec::Vec<datumesh_core::DescribeExtension>
pub datumesh_core::Described::facets: core::option::Option<alloc::collections::btree::map::BTreeMap<alloc::string::String, alloc::vec::Vec<alloc::string::String>>>
#[non_exhaustive] pub struct datumesh_core::FindResult
pub datumesh_core::FindResult::facets: core::option::Option<alloc::collections::btree::map::BTreeMap<alloc::string::String, alloc::vec::Vec<alloc::string::String>>>
pub datumesh_core::FindResult::publisher: core::option::Option<alloc::string::String>
pub datumesh_core::FindResult::source: core::option::Option<alloc::string::String>
impl core::clone::Clone for datumesh_core::FindResult
pub fn datumesh_core::FindResult::clone(&self) -> Self
impl core::cmp::Eq for datumesh_core::FindResult
impl core::cmp::PartialEq for datumesh_core::FindResult
pub fn datumesh_core::FindResult::eq(&self, &Self) -> bool
impl core::fmt::Debug for datumesh_core::FindResult
pub fn datumesh_core::FindResult::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
impl core::marker::StructuralPartialEq for datumesh_core::FindResult
pub fn datumesh_core::FunctionAnswer::with_facets(self, alloc::collections::btree::map::BTreeMap<alloc::string::String, alloc::vec::Vec<alloc::string::String>>) -> datumesh_core::Result<datumesh_core::FunctionAnswer>
pub fn datumesh_core::Resolution::chain(&str, &str, &str) -> datumesh_core::Result<datumesh_core::Resolution>
pub fn datumesh_core::check_find_result(&[u8]) -> datumesh_core::Result<datumesh_core::FindResult>
pub fn datumesh_core::fold_label(&str) -> alloc::string::String
```

Every addition is on a `#[non_exhaustive]` type, or is a new function, a new variant of a `#[non_exhaustive]` enum, or a
new field of a `#[non_exhaustive]` struct (`Described`, `ArgExtras`), so no caller breaks. `cargo-semver-checks` against
0.3.10 reports no semver update required (202 checks pass, 58 skipped).
