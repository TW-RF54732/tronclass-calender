use serde::Deserialize;
use serde_json;

use std::{error::Error, fs, path::PathBuf};

#[derive(Deserialize, Debug)]
pub struct Config {
    pub settings: Settings,
    pub apis: Apis,
}

#[derive(Deserialize, Debug)]
pub struct Settings {
    pub session_key: String,
    pub user_id: String,
    pub web_access_key: String,
    /// 抓取間隔（秒）
    pub fetch_interval: i32,
}

#[derive(Deserialize, Debug)]
pub struct Apis {
    /// TronClass 站台根網址
    pub base_url: String,
    /// 課程列表，`{user_id}` 會被取代
    pub courses: String,
    /// 課程活動，`{course_id}` 會被取代
    pub activities: String,
    /// 課程考試列表，`{course_id}` 會被取代
    pub exam_list: String,
}

impl Config {
    pub fn load(path: &str) -> Result<Config, Box<dyn std::error::Error>> {
        let text = std::fs::read_to_string(path)?; // 步驟 1：讀檔
        let mut config: Config = serde_json::from_str(&text)?; // 步驟 2：解析

        let uid = &config.settings.user_id;
        config.apis.base_url = config.apis.base_url.replace("user_id", uid);
        config.apis.courses = config.apis.courses.replace("user_id", uid);
        config.apis.activities = config.apis.activities.replace("user_id", uid);
        config.apis.exam_list = config.apis.exam_list.replace("user_id", uid);
        Ok(config)
    }
}

impl Apis {
    pub fn base_url(&self, course_id: &str) -> String {
        self.base_url.replace("{course_id}", course_id)
    }
    pub fn courses_url(&self, course_id: &str) -> String {
        self.courses.replace("{course_id}", course_id)
    }
    pub fn activities_url(&self, course_id: &str) -> String {
        self.activities.replace("{course_id}", course_id)
    }
    pub fn exam_list_url(&self, course_id: &str) -> String {
        self.exam_list.replace("{course_id}", course_id)
    }
}

