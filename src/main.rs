use serde::{Deserialize, Serialize};
use std::io::Result;

#[derive(Debug, Deserialize, Serialize)]
struct Paragraph {
    name: String,
}

#[derive(Debug, Deserialize, Serialize)]
struct Article {
    article: String,
    author: String,
    paragraph: Vec<Paragraph>,
}

fn json_converter(article: Article) -> Result<String> {
    let json = serde_json::to_string_pretty(&article)?;
    // println!("{json}");
    Ok(json)
}

fn main() {
    let article = Article {
        article: "How to work with JSON in Rust".to_string(),
        author: "Ajit Ghising".to_string(),
        paragraph: vec![
            Paragraph {
                name: "Convert into JSON format".to_string(),
            },
            Paragraph {
                name: "Body of the paragraph".to_string(),
            },
            Paragraph {
                name: "End of the paragraph".to_string(),
            },
        ],
    };

    let json_result = json_converter(article);
    match json_result {
        Ok(json) => println!("{json}"),
        Err(error) => {
            eprint!("There is something wrong:{}", error);
            std::process::exit(1);
        }
    }
}
