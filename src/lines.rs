/// Lines that hold code. Comments are already blanked out by the parser.
pub fn of_code(code: &str) -> u32 {
    code.lines()
        .filter(|line| !line.trim().is_empty())
        .fold(0, |count, _| count + 1)
}
