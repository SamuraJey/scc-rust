use std::collections::HashSet;
pub fn unique_contents<'a>(items: impl IntoIterator<Item = &'a str>) -> usize {
    items.into_iter().collect::<HashSet<_>>().len()
}
