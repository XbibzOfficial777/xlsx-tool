use super::*;
pub fn request(c: &reqwest::Client, cfg: &Config) -> reqwest::RequestBuilder {
    c.post(format!(
        "{}/chat/completions",
        cfg.agnes_base_url.trim_end_matches('/')
    ))
    .bearer_auth(&cfg.api_key)
}
