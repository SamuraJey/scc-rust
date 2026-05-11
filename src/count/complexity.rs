pub fn simple_complexity(line: &str) -> usize {
    let l = line.trim();
    [" if ", " for ", " while ", " match ", " case ", "&&", "||"]
        .iter()
        .filter(|needle| l.contains(**needle))
        .count()
}
