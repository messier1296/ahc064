use proconio::input;
pub struct Input {
    pub departure: Vec<Vec<u8>>,
}

impl Input {
    pub fn new() -> Self {
        input! {
            _:usize,
            departure:[[u8;10];10],
        }
        Input { departure }
    }
}
