use serde::Deserialize;
use serde_json;

use std::{error::Error, fs, path::PathBuf};

#[derive(Deserialize, Debug)]
pub struct Config {
    pub settings: Settings,
    pub apis: Apis,
}

#[derive(Deserialize,Debug)]
pub struct Settings{
    pub session_key : String,
    pub user_id : String,
    pub web_access_key : String,
    /// 抓取間隔（秒）
    pub fetch_interval : i32
}

#[derive(Deserialize,Debug)]
pub struct Apis{
    /// TronClass 站台根網址
    pub base_url : String,
    /// 課程列表，`{user_id}` 會被取代
    pub courses : String,
    /// 課程活動，`{course_id}` 會被取代
    pub activities : String,
    /// 課程考試列表，`{course_id}` 會被取代
    pub exam_list : String,
}

impl Config {
    pub fn load(path: &str) -> Result<Config, Box<dyn std::error::Error>> {
        let text = std::fs::read_to_string(path)?;    // 步驟 1：讀檔
        let config = serde_json::from_str(&text)?;    // 步驟 2：解析
        Ok(config)
    }
}