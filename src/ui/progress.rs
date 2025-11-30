use std::io::{self, Read, Write, BufReader, BufWriter};
use std::sync::mpsc::Sender;

// Wrapper pour suivre la progression lors de la copie de données
pub struct ProgressReader {
    inner: Box<dyn Read>,
    total_size: u64,
    bytes_read: u64,
    progress_sender: Option<Sender<(f32, String)>>,
    stage: String,
    stage_start_progress: f32,
    stage_end_progress: f32,
}

impl ProgressReader {
    pub fn new<R: Read + 'static>(
        reader: R,
        total_size: u64,
        progress_sender: Option<Sender<(f32, String)>>,
        stage: String,
        stage_start_progress: f32,
        stage_end_progress: f32,
    ) -> Self {
        // Utiliser un BufReader avec un buffer de 2MB pour optimiser les I/O (beaucoup plus agressif)
        let buffered = BufReader::with_capacity(2 * 1024 * 1024, reader);
        Self {
            inner: Box::new(buffered),
            total_size,
            bytes_read: 0,
            progress_sender,
            stage,
            stage_start_progress,
            stage_end_progress,
        }
    }

    fn update_progress(&mut self) {
        if let Some(ref sender) = self.progress_sender {
            if self.total_size > 0 {
                let file_progress = self.bytes_read as f32 / self.total_size as f32;
                let overall_progress = self.stage_start_progress
                    + (file_progress * (self.stage_end_progress - self.stage_start_progress));
                let _ = sender.send((overall_progress, self.stage.clone()));
            }
        }
    }
}

impl Read for ProgressReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let bytes = self.inner.read(buf)?;
        self.bytes_read += bytes as u64;
        // Mettre à jour la progression moins fréquemment (tous les 2MB) pour réduire la surcharge
        if self.bytes_read % (2 * 1024 * 1024) == 0 || bytes == 0 {
            self.update_progress();
        }
        Ok(bytes)
    }
}

pub struct ProgressWriter<W: Write> {
    inner: W,
    total_size: u64,
    bytes_written: u64,
    progress_sender: Option<Sender<(f32, String)>>,
    stage: String,
    stage_start_progress: f32,
    stage_end_progress: f32,
}

impl<W: Write> ProgressWriter<W> {
    pub fn new(
        writer: W,
        total_size: u64,
        progress_sender: Option<Sender<(f32, String)>>,
        stage: String,
        stage_start_progress: f32,
        stage_end_progress: f32,
    ) -> Self {
        Self {
            inner: writer,
            total_size,
            bytes_written: 0,
            progress_sender,
            stage,
            stage_start_progress,
            stage_end_progress,
        }
    }

    fn update_progress(&mut self) {
        if let Some(ref sender) = self.progress_sender {
            if self.total_size > 0 {
                let file_progress = self.bytes_written as f32 / self.total_size as f32;
                let overall_progress = self.stage_start_progress
                    + (file_progress * (self.stage_end_progress - self.stage_start_progress));
                let _ = sender.send((overall_progress, self.stage.clone()));
            }
        }
    }
}

impl<W: Write> Write for ProgressWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let bytes = self.inner.write(buf)?;
        self.bytes_written += bytes as u64;
        self.update_progress();
        Ok(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

