use std::fs;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use tempfile::tempdir;
use super::zipping::Zipper;
use zip::{CompressionMethod, ZipArchive};

fn create_file(path: &Path, content: &str) {
    fs::write(path, content).unwrap();
}

#[test]
fn test_zipper_new() {
    let z = Zipper::new(Some(CompressionMethod::Deflated));
    assert!(z.compress);
    assert_eq!(z.compression_method, Some(CompressionMethod::Deflated));

    let z2 = Zipper::new(None);
    assert_eq!(z2.compress, false);
    assert_eq!(z2.compression_method, None);
}

#[test]
fn test_zip_file() {
    let temp = tempdir().unwrap();
    let src = temp.path().join("hello.txt");
    let zip_path = temp.path().join("hello.zip");

    create_file(&src, "Hello, World!\n");

    let zipper = Zipper::new(Some(CompressionMethod::Deflated));
    zipper.zip_file(src.to_str().unwrap(), zip_path.to_str().unwrap()).unwrap();

    // Verify ZIP exists
    assert!(zip_path.exists());

    // Verify contents
    let file = File::open(zip_path).unwrap();
    let mut archive = ZipArchive::new(file).unwrap();
    let mut zipped = archive.by_index(0).unwrap();

    let mut extracted = String::new();
    zipped.read_to_string(&mut extracted).unwrap();

    assert_eq!(extracted, "Hello, World!\n");
}

#[test]
fn test_zip_dir() {
    let temp = tempdir().unwrap();
    let src_dir = temp.path().join("src");
    let zip_path = temp.path().join("dir.zip");

    fs::create_dir(&src_dir).unwrap();
    create_file(&src_dir.join("a.txt"), "A");
    create_file(&src_dir.join("b.txt"), "B");

    let zipper = Zipper::new(Some(CompressionMethod::Stored));
    zipper.zip_dir(src_dir.to_str().unwrap(), zip_path.to_str().unwrap()).unwrap();

    let file = File::open(zip_path).unwrap();
    let archive = ZipArchive::new(file).unwrap();

    // Should contain exactly 2 files
    assert_eq!(archive.len(), 2);
}

#[test]
fn test_unzip() {
    let temp = tempdir().unwrap();

    // Setup source directory to zip
    let src_dir = temp.path().join("src");
    fs::create_dir(&src_dir).unwrap();
    create_file(&src_dir.join("test.txt"), "Content");

    // Paths
    let zip_file = temp.path().join("archive.zip");
    let out_dir = temp.path().join("out");

    // Zip it
    let zipper = Zipper::new(Some(CompressionMethod::Stored));
    zipper.zip_dir(src_dir.to_str().unwrap(), zip_file.to_str().unwrap()).unwrap();

    // Unzip it
    zipper.unzip(zip_file.to_str().unwrap(), out_dir.to_str().unwrap()).unwrap();

    // Ensure file extracted
    let extracted = out_dir.join("test.txt");
    assert!(extracted.exists());
    let content = fs::read_to_string(extracted).unwrap();
    assert_eq!(content, "Content");
}

#[test]
fn test_sanitize_path() {
    let zipper = Zipper::new(None);
    let sanitized = zipper.sanitize_path("/base", "../../etc/passwd");

    // Must NOT escape /base
    assert!(sanitized.starts_with("/base"));
    assert_eq!(sanitized.to_string_lossy().replace("\\", "/"), "/base/etc/passwd");
}

