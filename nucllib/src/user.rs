use std::path::PathBuf;

pub struct Uid(pub i32);
pub struct Gid(pub i32);

pub struct User {
    /// Username
    pub name: String,
    /// User ID
    pub uid: Uid,
    /// Group ID
    pub gid: Gid,
    /// User information
    #[cfg(not(all(target_os = "android", target_pointer_width = "32")))]
    pub real_name: String,
    /// Home directory
    pub dir: PathBuf,
    /// Path to shell
    pub shell: PathBuf,
}
