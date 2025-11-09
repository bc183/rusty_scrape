use std::{
    collections::HashMap,
    fs::{File, OpenOptions},
    io::{BufWriter, Write},
};

use reqwest::blocking::Client;
use scraper::{Html, Selector};

use crate::website::Website;

pub struct Scraper {
    website: Website,
    web_client: Client,
    max_depth: u8,
}

#[derive(Clone, Debug)]
struct Webpage {
    url: String,
    depth: u8,
    html: Option<Html>,
}

impl Scraper {
    pub fn new(website: Website) -> Scraper {
        Scraper {
            website,
            web_client: reqwest::blocking::Client::new(),
            max_depth: 10,
        }
    }

    fn read_webpage(&self, url: &str) -> Result<Html, String> {
        let page_content = self
            .web_client
            .get(url)
            .send()
            .and_then(|response| response.text())
            .map_err(|e| e.to_string());
        Ok(Html::parse_document(page_content.unwrap().as_str()))
    }

    pub fn start(&self) -> Result<(), String> {
        // append the main site to the queue
        let mut queue: Vec<Webpage> = vec![];
        let mut page_content_map: HashMap<String, Webpage> = Default::default();
        let webpage = Webpage {
            url: self.website.url.clone(),
            depth: 0,
            html: None,
        };
        queue.push(webpage);
        while queue.len() > 0 {
            let mut page = queue.pop().unwrap();
            // check if the page depth is greather than max_depth
            if page.depth > self.max_depth {
                continue;
            }
            if !page.url.contains("https") {
                println!("Invalid url {}", page.url);
                continue;
            }
            if !page.url.contains(&self.website.url) {
                println!("Another site's url {}", page.url);
                continue;
            }
            println!("Reading webpage {:?}", page);
            let html: Result<Html, String> = match self.read_webpage(&page.url) {
                Ok(content) => Ok(content),
                Err(e) => Err(e.to_string()),
            };
            if html.is_err() {
                println!("Error when reading webpage {:?}", html.err());
                continue;
            }
            page.html = Some(html.unwrap());
            let page_url = page.url.clone();
            page_content_map.insert(page_url.clone(), page.clone());
            let a_selector = Selector::parse("a").unwrap();
            for a_tag in page.html.unwrap().select(&a_selector) {
                // append to queue
                let mut url = match a_tag.attr("href") {
                    Some(v) => v.to_string(),
                    None => String::from(""),
                };

                // check if url is a relative url and append the main url
                if url.starts_with("/") {
                    // relative url
                    url = self.website.url.clone() + url.as_str();
                }

                // check if we have already visited this url
                if page_content_map.contains_key(&url) {
                    println!("Already visited url {url}");
                    continue;
                }

                let page = Webpage {
                    url: url,
                    depth: page.depth + 1,
                    html: None,
                };
                queue.push(page.clone());
            }
        }
        // write page content
        let file = OpenOptions::new()
            .write(true)
            .read(true)
            .create(true)
            .open("output.txt")
            .unwrap();
        let mut writer = BufWriter::new(file);
        for (key, webpage) in page_content_map {
            let html_content = webpage.html.unwrap().html();
            writeln!(writer, "Url: {key}");
            writeln!(writer, "Content: {html_content}");
            writeln!(writer, "||||Separator||||\n\n\n\n");
        }
        print!("Ouput written successfully to file {}", self.website.url);
        Ok(())
    }
}
