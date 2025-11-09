#[derive(Debug)]
pub struct Website {
    pub url: String,
}

impl Website {
    pub fn new(url: String) -> Website {
        Website { url }
    }
}
