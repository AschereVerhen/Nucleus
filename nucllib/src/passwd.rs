use std::path::PathBuf;

use nuclerrors::NuclResult;

use crate::user::{Gid, Uid, User};

// This module is to parse passwd and be able to create minimal user structs from uid / name
//
pub struct Passwd;

impl Passwd {
    pub fn path() -> PathBuf {
        PathBuf::from("/etc/passwd")
    }

    pub fn content() -> NuclResult<String> {
        let path = Self::path();
        let content = std::fs::read_to_string(path)?;
        return Ok(content);
    }

    pub fn parse_user(uid: u32) -> Option<User> {
        let content = Self::content().ok()?;
        let line_containing_uid = content
            .lines()
            .find(|s| s.split(":").nth(2).is_some_and(|f| f == &uid.to_string()))?;
        let line_broken: Vec<&str> = line_containing_uid.split(":").collect();
        return Some(User {
            name: line_broken[0].to_string(),
            uid: Uid(line_broken[2].parse().ok()?),
            gid: Gid(line_broken[3].parse().ok()?),
            real_name: line_broken[4].to_string(),
            dir: PathBuf::from(line_broken[5]),
            shell: PathBuf::from(line_broken[6]),
        });
    }
}
