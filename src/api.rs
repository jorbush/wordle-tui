use chrono::Local;
use reqwest::Client;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct WordleWord {
    pub solution: String,
}

pub async fn fetch_todays_word() -> Result<String, reqwest::Error> {
    let today = Local::now().format("%Y-%m-%d").to_string();
    let url = format!("https://www.nytimes.com/svc/wordle/v2/{}.json", today);
    
    let client = Client::new();
    let resp = client.get(&url).send().await?.json::<WordleWord>().await?;
    
    Ok(resp.solution)
}
