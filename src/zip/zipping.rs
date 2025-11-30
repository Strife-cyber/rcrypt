use std::fs;
use std::fs::File;
use walkdir::WalkDir;
use zip::write::FileOptions;
use std::path::{Path, PathBuf};
use zip::{CompressionMethod, ZipArchive};

pub struct Zipper {
    pub compress: bool,
    pub compression_method: Option<CompressionMethod>,
}

impl Zipper {
    pub fn new(compression_method: Option<CompressionMethod>) -> Self {
        Zipper {
            compress: compression_method.is_some(),
            compression_method,
        }
    }

    pub fn zip_dir(&self, src_dir: &str, dst_file: &str) -> zip::result::ZipResult<()> {
        let path = Path::new(src_dir);
        let file = File::create(dst_file)?;
        let mut zip = zip::ZipWriter::new(file);

        let mut options: FileOptions<'_, ()> = FileOptions::default();

        if let Some(method) = self.compression_method {
            options = options.compression_method(method).unix_permissions(0o755);
        }

        for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
            let entry_path = entry.path();
            let name = entry_path.strip_prefix(path).unwrap();

            if entry_path.is_file() {
                zip.start_file(name.to_string_lossy(), options)?;
                let mut f = File::open(entry_path)?;
                std::io::copy(&mut f, &mut zip)?;
            } else if !name.as_os_str().is_empty() {
                zip.add_directory(name.to_string_lossy(), options)?;
            }
        }

        zip.finish()?;
        Ok(())
    }

    pub fn zip_file(&self, src_file: &str, dst_file: &str) -> zip::result::ZipResult<()> {
        let f = File::create(dst_file)?;
        let mut zip = zip::ZipWriter::new(f);

        let mut options: FileOptions<'_, ()> = FileOptions::default();

        if let Some(method) = self.compression_method {
            options = options.compression_method(method).unix_permissions(0o755);
        }

        // Extraire uniquement le nom du fichier depuis le chemin complet
        let file_name = Path::new(src_file)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(src_file);

        zip.start_file(file_name, options)?;

        // Utiliser std::io::copy pour streamer les données par chunks au lieu de charger tout en mémoire
        let mut file = File::open(src_file)?;
        std::io::copy(&mut file, &mut zip)?;

        zip.finish()?;
        Ok(())
    }

    pub fn unzip(&self, src_file: &str, dst_dir: &str) -> zip::result::ZipResult<()> {
        let file = File::open(src_file)?;
        let mut archive = ZipArchive::new(file)?;

        for i in 0..archive.len() {
            let mut file = archive.by_index(i)?;
            let out_path =  self.sanitize_path(dst_dir, file.name());

            if file.is_dir() {
                fs::create_dir_all(&out_path)?;
            } else {
                if let Some(p) = out_path.parent() {
                    fs::create_dir_all(&p)?;
                }
                let mut out_file = File::create(&out_path)?;
                std::io::copy(&mut file, &mut out_file)?;
            }
        }

        Ok(())
    }

    pub(super) fn sanitize_path(&self, base: &str, name: &str) -> PathBuf {
        let normalized = Path::new(name)
            .components()
            .filter(|c| match c {
                std::path::Component::Normal(_) => true,
                std::path::Component::Prefix(_)
                | std::path::Component::RootDir
                | std::path::Component::ParentDir
                | std::path::Component::CurDir => false,
            })
            .fold(PathBuf::new(), |mut acc, p| {
                acc.push(p);
                acc
            });

        Path::new(&base).join(&normalized)
    }
}
