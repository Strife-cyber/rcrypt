use std::fs;
use std::path::{Path, PathBuf};

pub fn to_zip_path(input_path: &str) -> PathBuf {
    let path = Path::new(input_path);

    if path.is_file() {
        // Replace extension with .zip
        let mut zip_path = path.to_path_buf();
        zip_path.set_extension("zip");
        zip_path
    } else if path.is_dir() {
        // Append .zip to the directory name
        let mut zip_path = path.to_path_buf();
        let dir_name = path.file_name().unwrap(); // safe if valid directory
        zip_path.set_file_name(format!("{}.zip", dir_name.to_string_lossy()));
        zip_path
    } else {
        panic!("Path does not exist");
    }
}

pub fn remove_folder(path: &Path) -> Result<(), String> {
    fs::remove_dir_all(path).unwrap();
    Ok(())
}

pub fn remove_file(path: &Path) -> Result<(), String> {
    fs::remove_file(path).unwrap();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use std::fs::{self, File};

    #[test]
    fn test_to_zip_path_file() {
        let temp = tempdir().unwrap();
        let file_path = temp.path().join("test.txt");
        File::create(&file_path).unwrap();

        let zip_path = to_zip_path(file_path.to_str().unwrap());
        assert!(zip_path.ends_with("test.zip"));
        assert_eq!(zip_path.parent().unwrap(), file_path.parent().unwrap());
    }

    #[test]
    fn test_to_zip_path_dir() {
        let temp = tempdir().unwrap();
        let dir_path = temp.path().join("my_folder");
        fs::create_dir(&dir_path).unwrap();

        let zip_path = to_zip_path(dir_path.to_str().unwrap());
        assert!(zip_path.ends_with("my_folder.zip"));
        assert_eq!(zip_path.parent().unwrap(), dir_path.parent().unwrap());
    }

    #[test]
    #[should_panic(expected = "Path does not exist")]
    fn test_to_zip_path_nonexistent() {
        let fake_path = "/this/path/does/not/exist";
        to_zip_path(fake_path);
    }

    #[test]
    fn test_remove_folder() {
        let temp = tempdir().unwrap();
        let folder = temp.path().join("remove_me");
        fs::create_dir(&folder).unwrap();
        // Add a file inside
        File::create(folder.join("file.txt")).unwrap();

        assert!(folder.exists());
        remove_folder(&folder).unwrap();
        assert!(!folder.exists());
    }

    #[test]
    fn test_remove_file() {
        let temp = tempdir().unwrap();
        let file_path = temp.path().join("test.txt");
        File::create(&file_path).unwrap();
        assert!(file_path.exists());
        remove_file(&file_path).unwrap();
        assert!(!file_path.exists());
    }
}
