use std::path::PathBuf;
use std::io::Write;
use anyhow::Result;
use tokio::sync::mpsc;
use futures_util::StreamExt;
use crate::events::AppEvent;
use crate::events::DownloadProgress;

pub struct Downloader {
    event_sender: mpsc::UnboundedSender<AppEvent>,
}

impl Downloader {
    pub fn new(event_sender: mpsc::UnboundedSender<AppEvent>) -> Result<Self> {
        Ok(Self {
            event_sender,
        })
    }
    
    pub async fn download(&self, url: &str, destination_dir: &PathBuf) -> Result<()> {
        let client = reqwest::Client::new();
        
        // Start the request
        let response = client.get(url).send().await?;
        
        // Check if the request was successful
        if !response.status().is_success() {
            return Err(anyhow::anyhow!("Download failed with status: {}", response.status()));
        }
        
        // Get content length for progress tracking
        let total_size = response.content_length();
        
        // Extract filename from URL or use a default
        let filename = url.split('/').last()
            .and_then(|name| if name.is_empty() { None } else { Some(name) })
            .unwrap_or("download")
            .split('?').next() // Remove query parameters
            .unwrap_or("download");
            
        // Create the full file path
        let file_path = destination_dir.join(filename);
        
        // Ensure the destination directory exists
        if let Some(parent) = file_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        
        // Create the file
        let mut file = std::fs::File::create(&file_path)?;
        let mut downloaded = 0u64;
        
        // Send initial progress
        let initial_progress = DownloadProgress {
            progress: 0.0,
            downloaded: 0,
            total: total_size,
            speed: 0.0,
            eta: None,
            status: "Downloading".to_string(),
            url: url.to_string(),
            filename: filename.to_string(),
            error: None,
            paused: false,
            total_items: None,
            failed_items: None,
            skipped_items: None,
        };
        
        let _ = self.event_sender.send(AppEvent::DownloadProgress {
            url: url.to_string(),
            progress: initial_progress,
        });
        
        // Download the file in chunks
        let mut stream = response.bytes_stream();
        let start_time = std::time::Instant::now();
        let mut last_update = start_time;
        
        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            file.write_all(&chunk)?;
            downloaded += chunk.len() as u64;
            
            // Update progress every 100ms to avoid too frequent updates
            let now = std::time::Instant::now();
            if now.duration_since(last_update).as_millis() > 100 {
                let elapsed = now.duration_since(start_time).as_secs_f64();
                let speed = if elapsed > 0.0 { downloaded as f64 / elapsed } else { 0.0 };
                
                let progress = if let Some(total) = total_size {
                    downloaded as f32 / total as f32
                } else {
                    0.0 // Unknown size
                };
                
                let eta = if let Some(total) = total_size {
                    if speed > 0.0 {
                        Some(((total - downloaded) as f64 / speed) as u64)
                    } else {
                        None
                    }
                } else {
                    None
                };
                
                let updated_progress = DownloadProgress {
                    progress,
                    downloaded,
                    total: total_size,
                    speed,
                    eta,
                    status: "Downloading".to_string(),
                    url: url.to_string(),
                    filename: filename.to_string(),
                    error: None,
                    paused: false,
                    total_items: None,
                    failed_items: None,
                    skipped_items: None,
                };
                
                let _ = self.event_sender.send(AppEvent::DownloadProgress {
                    url: url.to_string(),
                    progress: updated_progress,
                });
                
                last_update = now;
            }
        }
        
        // Ensure the file is properly written
        file.flush()?;
        
        // Send completion event
        let _ = self.event_sender.send(AppEvent::DownloadComplete {
            url: url.to_string(),
            path: file_path,
        });
        
        Ok(())
    }
}
