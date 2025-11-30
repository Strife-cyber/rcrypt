use std::fs;
use std::fs::File;
use std::io::{Read, Write, BufWriter};
use walkdir::WalkDir;
use zip::write::FileOptions;
use std::path::{Path, PathBuf};
use zip::{CompressionMethod, ZipArchive};
use std::sync::mpsc::Sender;
use rayon::prelude::*;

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
        self.zip_dir_with_progress(src_dir, dst_file, None, 0.0, 1.0)
    }

    pub fn zip_dir_with_progress(
        &self,
        src_dir: &str,
        dst_file: &str,
        progress_sender: Option<Sender<(f32, String)>>,
        start_progress: f32,
        end_progress: f32,
    ) -> zip::result::ZipResult<()> {
        let path = Path::new(src_dir);
        let file = File::create(dst_file)?;
        // Utiliser BufWriter avec un buffer de 2MB pour optimiser les écritures (beaucoup plus agressif)
        let buffered = BufWriter::with_capacity(2 * 1024 * 1024, file);
        let mut zip = zip::ZipWriter::new(buffered);

        let mut options: FileOptions<'_, ()> = FileOptions::default();

        if let Some(method) = self.compression_method {
            options = options.compression_method(method).unix_permissions(0o755);
        }

        // Calculer la taille totale pour la progression
        let mut total_size = 0u64;
        let mut file_count = 0u64;
        for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
            if entry.path().is_file() {
                if let Ok(metadata) = entry.metadata() {
                    total_size += metadata.len();
                    file_count += 1;
                }
            }
        }

        // Collecter tous les fichiers et dossiers d'abord
        let mut entries: Vec<_> = WalkDir::new(path)
            .into_iter()
            .filter_map(|e| e.ok())
            .collect();
        
        // Trier pour traiter les dossiers d'abord, puis les fichiers
        entries.sort_by_key(|e| (!e.path().is_dir(), e.path().to_path_buf()));

        // Séparer les fichiers des dossiers pour traitement parallèle
        let (dirs, files): (Vec<_>, Vec<_>) = entries.into_iter()
            .partition(|e| e.path().is_dir());

        // Ajouter les dossiers d'abord
        for entry in dirs {
            let name = entry.path().strip_prefix(path).unwrap();
            if !name.as_os_str().is_empty() {
                zip.add_directory(name.to_string_lossy(), options)?;
            }
        }

        // Traiter les fichiers - lire en parallèle puis écrire séquentiellement
        let files_data: Vec<_> = files.into_par_iter()
            .filter(|e| e.path().is_file())
            .map(|entry| {
                let entry_path = entry.path();
                let name = entry_path.strip_prefix(path).unwrap().to_string_lossy().to_string();
                let file_size = entry_path.metadata().ok()?.len();
                let data = std::fs::read(entry_path).ok()?;
                Some((name, data, file_size))
            })
            .filter_map(|x| x)
            .collect();

        let mut processed_size = 0u64;
        let mut processed_files = 0u64;

        for (name, data, file_size) in files_data {
            zip.start_file(&name, options)?;
            
            // Calculer la progression pour ce fichier
            let file_start_progress = start_progress
                + ((processed_size as f32 / total_size as f32) * (end_progress - start_progress));
            let file_end_progress = start_progress
                + (((processed_size + file_size) as f32 / total_size as f32) * (end_progress - start_progress));
            
            // Écrire les données en chunks de 2MB pour mettre à jour la progression
            let chunk_size = 2 * 1024 * 1024;
            let mut offset = 0;
            
            while offset < data.len() {
                let end = std::cmp::min(offset + chunk_size, data.len());
                zip.write_all(&data[offset..end])?;
                
                // Mettre à jour la progression
                if let Some(ref sender) = progress_sender {
                    let file_progress = end as f32 / file_size as f32;
                    let overall_progress = file_start_progress
                        + (file_progress * (file_end_progress - file_start_progress));
                    let _ = sender.send((overall_progress, format!("Compression en cours... ({}/{} fichiers)", processed_files + 1, file_count)));
                }
                
                offset = end;
            }
            
            processed_size += file_size;
            processed_files += 1;
        }

        zip.finish()?;
        Ok(())
    }

    pub fn zip_file(&self, src_file: &str, dst_file: &str) -> zip::result::ZipResult<()> {
        self.zip_file_with_progress(src_file, dst_file, None, 0.0, 1.0)
    }

    pub fn zip_file_with_progress(
        &self,
        src_file: &str,
        dst_file: &str,
        progress_sender: Option<Sender<(f32, String)>>,
        start_progress: f32,
        end_progress: f32,
    ) -> zip::result::ZipResult<()> {
        let f = File::create(dst_file)?;
        // Utiliser BufWriter avec un buffer de 2MB pour optimiser les écritures
        let buffered = BufWriter::with_capacity(2 * 1024 * 1024, f);
        let mut zip = zip::ZipWriter::new(buffered);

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

        // Obtenir la taille du fichier pour la progression
        let file_size = std::fs::metadata(src_file)?.len();
        
        // Utiliser un wrapper de progression pour suivre les bytes copiés
        let file = File::open(src_file)?;
        let mut progress_reader = crate::ui::progress::ProgressReader::new(
            file,
            file_size,
            progress_sender.clone(),
            "Compression en cours...".to_string(),
            start_progress,
            end_progress,
        );
        
        // Utiliser un buffer beaucoup plus grand pour la copie (2MB) - utilise plus de CPU
        let mut buffer = vec![0u8; 2 * 1024 * 1024];
        loop {
            let bytes_read = progress_reader.read(&mut buffer)?;
            if bytes_read == 0 {
                break;
            }
            zip.write_all(&buffer[..bytes_read])?;
        }

        zip.finish()?;
        Ok(())
    }

    pub fn unzip(&self, src_file: &str, dst_dir: &str) -> zip::result::ZipResult<()> {
        self.unzip_with_progress(src_file, dst_dir, None, 0.0, 1.0)
    }

    pub fn unzip_with_progress(
        &self,
        src_file: &str,
        dst_dir: &str,
        progress_sender: Option<Sender<(f32, String)>>,
        start_progress: f32,
        end_progress: f32,
    ) -> zip::result::ZipResult<()> {
        let file = File::open(src_file)?;
        let mut archive = ZipArchive::new(file)?;

        let total_files = archive.len();
        // Calculer la taille totale en parcourant une première fois
        let mut total_size = 0u64;
        for i in 0..archive.len() {
            if let Ok(file) = archive.by_index(i) {
                if file.is_file() {
                    total_size += file.size();
                }
            }
        }

        let mut processed_size = 0u64;
        let mut processed_files = 0u64;

        for i in 0..archive.len() {
            let mut file = archive.by_index(i)?;
            let out_path = self.sanitize_path(dst_dir, file.name());

            if file.is_dir() {
                fs::create_dir_all(&out_path)?;
            } else {
                if let Some(p) = out_path.parent() {
                    fs::create_dir_all(&p)?;
                }
                let file_size = file.size();
                
                // Calculer la progression pour ce fichier
                let file_start_progress = start_progress
                    + ((processed_size as f32 / total_size as f32) * (end_progress - start_progress));
                let file_end_progress = start_progress
                    + (((processed_size + file_size) as f32 / total_size as f32) * (end_progress - start_progress));
                
                // Utiliser un buffer de 2MB pour optimiser les I/O (beaucoup plus agressif)
                let mut out_file = BufWriter::with_capacity(2 * 1024 * 1024, File::create(&out_path)?);
                let mut buffer = vec![0u8; 2 * 1024 * 1024];
                let mut bytes_copied = 0u64;
                
                loop {
                    let bytes_read = file.read(&mut buffer)?;
                    if bytes_read == 0 {
                        break;
                    }
                    out_file.write_all(&buffer[..bytes_read])?;
                    bytes_copied += bytes_read as u64;
                    
                    // Mettre à jour la progression moins fréquemment (tous les 2MB)
                    if bytes_copied % (2 * 1024 * 1024) == 0 || bytes_read == 0 {
                        if let Some(ref sender) = progress_sender {
                            if file_size > 0 {
                                let file_progress = bytes_copied as f32 / file_size as f32;
                                let overall_progress = file_start_progress
                                    + (file_progress * (file_end_progress - file_start_progress));
                                let _ = sender.send((overall_progress, format!("Décompression en cours... ({}/{} fichiers)", processed_files + 1, total_files)));
                            }
                        }
                    }
                }
                out_file.flush()?;
                
                processed_size += file_size;
                processed_files += 1;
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
