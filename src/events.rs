use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

use crate::core::model::{DownloadItem, EmitPayload};

#[derive(Debug, Clone)]
pub enum AppEvent {
    DownloadProgress { 
        url: String, 
        progress: DownloadProgress 
    },
    DownloadComplete { 
        url: String, 
        path: PathBuf 
    },
    DownloadFailed { 
        url: String, 
        error: String 
    },
    DownloadPaused {
        url: String
    },
    DownloadResumed {
        url: String
    },
    ScrapeItem { 
        item: DownloadItem 
    },
    ScrapeDone { 
        payload: EmitPayload 
    },
    NavigateToTab { 
        tab: Tab 
    },
    ShowToast { 
        message: String, 
        level: ToastLevel 
    },
    ShowError {
        title: String,
        message: String,
    },
    PlaygroundExecutionComplete {
        output: String,
        console_logs: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Tab {
    QuickDownload,
    InstalledScripts,
    Playground,
    DownloadHistory,
    Settings,
    DownloadSession,
    ScrapeSession,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadProgress {
    pub progress: f32,
    pub downloaded: u64,
    pub total: Option<u64>,
    pub speed: f64, // bytes per second
    pub eta: Option<u64>, // seconds
    pub status: String,
    pub url: String,
    pub filename: String,
    pub error: Option<String>,
    pub paused: bool, // Whether the download is paused
    // Scrape statistics
    pub total_items: Option<u32>,    // Total number of items from scrape
    pub failed_items: Option<u32>,   // Number of failed downloads
    pub skipped_items: Option<u32>,  // Number of skipped (duplicate) items
}

#[derive(Debug, Clone)]
pub enum ToastLevel {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub struct Toast {
    pub message: String,
    pub level: ToastLevel,
    pub timestamp: std::time::Instant,
    pub duration: std::time::Duration,
}

impl Toast {
    pub fn new(message: String, level: ToastLevel) -> Self {
        Self {
            message,
            level,
            timestamp: std::time::Instant::now(),
            duration: std::time::Duration::from_secs(5),
        }
    }

    pub fn is_expired(&self) -> bool {
        self.timestamp.elapsed() > self.duration
    }
}

pub struct EventSystem {
    pub sender: mpsc::UnboundedSender<AppEvent>,
    pub receiver: mpsc::UnboundedReceiver<AppEvent>,
}

impl EventSystem {
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::unbounded_channel();
        Self { sender, receiver }
    }

    pub fn send(&self, event: AppEvent) {
        let _ = self.sender.send(event);
    }
}

impl Default for EventSystem {
    fn default() -> Self {
        Self::new()
    }
}
