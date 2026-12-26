/*!
A module for error.
*/

pub trait ErrorTo: std::fmt::Debug {
    fn next(&mut self, s: String);
}

impl ErrorTo for Vec<String> {
    fn next(&mut self, s: String) {
        self.push(s);
    }
}
