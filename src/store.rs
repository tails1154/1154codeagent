use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

const STORE_REPOSITORY: &str = "tails1154/tailscode-store";
const STORE_REF: &str = "main";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Catalog {
    pub schema: u32,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub name: String,
    pub kind: String,
    #[serde(default)]
    pub description: String,
    pub repository: String,
    #[serde(rename = "ref")]
    pub git_ref: String,
    pub path: String,
    pub version: String,
    #[serde(default)]
    pub verified: bool,
}

pub fn catalog() -> Result<Catalog> {
    let client = reqwest::blocking::Client::builder()
        .user_agent(format!("tailscode/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .context("creating the TailsCode Store client")?;
    let raw_url =
        format!("https://raw.githubusercontent.com/{STORE_REPOSITORY}/{STORE_REF}/index.json");
    if let Ok(response) = client.get(&raw_url).send() {
        if let Ok(response) = response.error_for_status() {
            if let Ok(catalog) = response.json::<Catalog>() {
                return Ok(catalog);
            }
        }
    }

    let api_url = format!(
        "https://api.github.com/repos/{STORE_REPOSITORY}/contents/index.json?ref={STORE_REF}"
    );
    let contents: serde_json::Value = client
        .get(api_url)
        .send()
        .context("fetching the TailsCode Store API fallback")?
        .error_for_status()
        .context("TailsCode Store API fallback failed")?
        .json()
        .context("parsing the TailsCode Store API response")?;
    let download_url = contents["download_url"]
        .as_str()
        .context("TailsCode Store API response has no download URL")?;
    client
        .get(download_url)
        .send()
        .context("downloading the TailsCode Store catalog")?
        .error_for_status()
        .context("TailsCode Store catalog download failed")?
        .json()
        .context("parsing the TailsCode Store catalog")
}
