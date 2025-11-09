use std::env;

use crate::{scraper::Scraper, website::Website};

mod scraper;
mod website;

fn main() {
    let args: Vec<String> = env::args().collect();
    let url = match &args.get(1) {
        Some(val) => val,
        None => "",
    };
    if url == "" {
        panic!("You should pass a website to scrape");
    }
    let scraper = Scraper::new(Website::new(url.to_string()));
    match scraper.start() {
        Ok(_) => {}
        Err(e) => panic!("Scraping failed {e}"),
    }
}
