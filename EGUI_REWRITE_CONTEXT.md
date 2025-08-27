# ICNX egui Rewrite - Complete Context & Requirements

## Application Overview
ICNX is a desktop downloader/scraper application that executes JavaScript scripts to scrape websites and download files. The current implementation uses Tauri (Rust backend) + React/TypeScript (frontend). This document provides complete context for rewriting it as a pure Rust application using egui for the GUI.

## Core Architecture & Features

### Current Stack
- **Backend**: Rust with Tauri framework
- **Frontend**: React + TypeScript + Vite + Monaco Editor
- **JavaScript Engine**: boa_engine (embedded JS runtime)
- **HTTP Client**: reqwest + ureq
- **Database**: SQLite via rusqlite
- **UI Framework**: React with Radix UI components + Tailwind CSS

### Target Stack (egui)
- **GUI**: egui (immediate mode GUI)
- **JavaScript Engine**: boa_engine (keep existing)
- **HTTP Client**: reqwest + ureq (keep existing) 
- **Database**: SQLite via rusqlite (keep existing)
- **Code Editor**: egui_code_editor or similar
- **File Dialogs**: rfd (keep existing)

## Application Structure

### Main Application Tabs/Views
1. **Quick Download** - Direct URL download interface
2. **Installed Scripts** - Browse and run JavaScript scraper scripts
3. **Playground** - Code editor for testing scripts
4. **Download History** - View past downloads and sessions
5. **Settings** - Application configuration
6. **Download Session** - Active download management
7. **Scrape Session** - Script execution results

### Core Data Models

```rust
// Keep existing models from src/core/model.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmitPayload {
    pub dir: Option<String>,
    pub items: Vec<DownloadItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadItem {
    pub url: String,
    pub filename: Option<String>,
    pub title: Option<String>,
    pub r#type: Option<String>,
    pub headers: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub default_download_dir: PathBuf,
    pub max_concurrent: usize,
    pub retries: u32,
    pub backoff_ms: u64,
    pub user_agent: String,
    pub theme: Theme, // Light/Dark
    pub language: String,
    pub enable_crash_reports: bool,
    pub enable_logging: bool,
    pub auto_close_downloads: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ScriptInfo {
    pub name: String,
    pub description: String,
    pub version: String,
    pub author: String,
    pub category: Option<String>,
    pub tags: Option<Vec<String>>,
    pub icon: Option<String>,
    pub website: Option<String>,
    pub supported_domains: Option<Vec<String>>,
    pub options: Option<Vec<ScriptOption>>,
    pub dir: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ScriptOption {
    pub id: String,
    pub r#type: String, // text, number, select, radio, checkbox
    pub label: String,
    pub description: Option<String>,
    pub required: Option<bool>,
    pub default: Option<serde_json::Value>,
    pub placeholder: Option<String>,
    pub min: Option<i32>,
    pub max: Option<i32>,
    pub options: Option<Vec<SelectOption>>,
    pub depends_on: Option<DependsOn>,
}
```

### Key Components to Implement in egui

#### 1. Main Application Window
```rust
pub struct IcnxApp {
    active_tab: Tab,
    settings: Settings,
    
    // Tab implementations
    quick_download: QuickDownloadTab,
    installed_scripts: InstalledScriptsTab,
    playground: PlaygroundTab,
    download_history: DownloadHistoryTab,
    settings_tab: SettingsTab,
    download_session: Option<DownloadSessionTab>,
    scrape_session: Option<ScrapeSessionTab>,
    
    // Shared state
    downloader: Arc<Downloader>,
    js_engine: Arc<Mutex<JsEngine>>,
    progress_system: Arc<Mutex<ProgressSystem>>,
    
    // UI state
    toasts: Vec<Toast>,
    dialogs: Vec<Dialog>,
}

#[derive(Debug, Clone, PartialEq)]
enum Tab {
    QuickDownload,
    InstalledScripts,
    Playground,
    DownloadHistory,
    Settings,
    DownloadSession,
    ScrapeSession,
}
```

#### 2. Quick Download Tab
- URL input field
- Destination folder picker
- Download button
- Progress cards for active downloads
- Recent downloads list

#### 3. Installed Scripts Tab
- Script grid/list view with cards
- Script metadata display (name, description, author, version)
- Run script button with options dialog
- Install new script functionality
- Script management (edit, delete)

#### 4. Playground Tab
- Code editor (egui_code_editor or custom text editor)
- Run button
- Output/results panel
- Save script functionality
- Syntax highlighting for JavaScript
- Error display

#### 5. Download History Tab
- Searchable/filterable table of past downloads
- Download session details
- File operations (open, delete, retry)
- Export functionality

#### 6. Settings Tab
- Download directory picker
- Concurrent downloads slider
- Retry settings
- User agent configuration
- Theme selection (Light/Dark)
- Language selection
- Logging options

### JavaScript Runtime Integration

Keep the existing `src/core/runtime.rs` JavaScript engine implementation:

```rust
pub struct JsEngine {
    result: Arc<Mutex<Option<EmitPayload>>>,
    // Remove Tauri-specific app handle, replace with egui ctx for events
}

impl JsEngine {
    // Core functionality remains the same:
    // - boa_engine JavaScript execution
    // - emit/emitPartial functions injection
    // - icnx.dom.fetch/select polyfills via ureq
    // - Promise pumping and timeout handling
    // - Error collection and reporting
}
```

### Download System Integration

Keep the existing `src/downloader/mod.rs` download engine:

```rust
pub struct Downloader {
    client: Client,
    semaphore: Arc<Semaphore>,
    cancel_token: CancellationToken,
}

// Features to maintain:
// - Concurrent downloads with semaphore
// - Progress tracking and reporting
// - Retry logic with exponential backoff
// - Cancellation support
// - Session management via SQLite
```

### Event System for egui

Replace Tauri events with internal channel-based system:

```rust
#[derive(Debug, Clone)]
pub enum AppEvent {
    DownloadProgress { url: String, progress: DownloadProgress },
    DownloadComplete { url: String, path: PathBuf },
    DownloadFailed { url: String, error: String },
    ScrapeItem { item: DownloadItem },
    ScrapeDone { payload: EmitPayload },
    NavigateToTab { tab: Tab },
    ShowToast { message: String, level: ToastLevel },
}

pub struct EventSystem {
    sender: tokio::sync::mpsc::UnboundedSender<AppEvent>,
    receiver: tokio::sync::mpsc::UnboundedReceiver<AppEvent>,
}
```

### File Structure for egui App

```
src/
├── main.rs                 # egui app entry point
├── app.rs                  # Main IcnxApp struct and impl
├── tabs/
│   ├── mod.rs
│   ├── quick_download.rs   # QuickDownloadTab
│   ├── installed_scripts.rs # InstalledScriptsTab  
│   ├── playground.rs       # PlaygroundTab
│   ├── download_history.rs # DownloadHistoryTab
│   ├── settings.rs         # SettingsTab
│   ├── download_session.rs # DownloadSessionTab
│   └── scrape_session.rs   # ScrapeSessionTab
├── components/
│   ├── mod.rs
│   ├── download_card.rs    # Download progress card
│   ├── script_card.rs      # Script info card
│   ├── code_editor.rs      # JavaScript code editor
│   ├── file_picker.rs      # Directory/file picker
│   ├── progress_bar.rs     # Progress bar component
│   ├── toast.rs            # Toast notifications
│   └── dialogs/
│       ├── mod.rs
│       ├── script_config.rs # Script options dialog
│       ├── save_script.rs   # Save script dialog
│       └── confirm.rs       # Confirmation dialog
├── core/                   # Keep existing
│   ├── mod.rs
│   ├── model.rs           # Data models
│   └── runtime.rs         # JavaScript engine (adapt for egui)
├── downloader/            # Keep existing
│   ├── mod.rs
│   └── session_db.rs
├── data/                  # Keep existing
│   └── mod.rs
├── events.rs              # Event system for egui
└── utils.rs               # Utility functions
```

### Key Dependencies for Cargo.toml

```toml
[dependencies]
# GUI
egui = "0.24"
eframe = { version = "0.24", default-features = false, features = [
    "default_fonts",
    "glow",
    "persistence",
] }
egui_extras = { version = "0.24", features = ["all_loaders"] }
egui_code_editor = "0.2" # For syntax highlighting

# Keep existing core dependencies
anyhow = "1.0"
thiserror = "1.0"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1", features = ["rt-multi-thread", "macros", "sync", "fs", "time"] }
reqwest = { version = "0.11", default-features = false, features = ["json", "gzip", "brotli", "deflate", "stream", "rustls-tls"] }
boa_engine = "0.17"
rusqlite = { version = "0.29", features = ["bundled"] }
directories = "5.0"
chrono = { version = "0.4", features = ["clock", "std", "serde"] }
uuid = { version = "1", features = ["v4", "serde"] }
url = "2.5"
rfd = "0.14" # File dialogs
ureq = { version = "2.9", features = ["tls", "gzip", "brotli"] }
scraper = "0.18"

# Remove Tauri dependencies
# Remove frontend dependencies (React, TypeScript, etc.)
```

### Script System Details

#### Script Discovery and Loading
- Scripts stored in `scripts/` directory
- Each script has `manifest.json` + `script.js`
- Auto-discovery on app startup
- Hot reload capability

#### Script Execution Flow
1. Load script source and manifest
2. Initialize boa_engine with polyfills
3. Inject `icnx` API (dom.fetch, dom.select, emit, emitPartial)
4. Execute script with timeout (15s default)
5. Collect emit/emitPartial results
6. Queue downloads via downloader system
7. Show results in scrape session tab

#### Script API (JavaScript)
```javascript
// Available in scripts:
icnx.emit(payload)           // Final result emission
icnx.emitPartial(item)       // Streaming item emission  
icnx.dom.fetch(url)          // HTTP GET request
icnx.dom.select(html, sel)   // CSS selector parsing
icnx.logger.info(msg)        // Logging functions
icnx.settings.get(key)       // Script option values
icnx.storage.get/set(k,v)    // Persistent storage

// Script entry points:
main(options)                // Generic entry point
onResolve(url, ctx)          // URL-specific entry point
```

### UI Design Patterns for egui

#### Theme System
```rust
fn apply_theme(ctx: &egui::Context, theme: Theme) {
    match theme {
        Theme::Dark => ctx.set_visuals(egui::Visuals::dark()),
        Theme::Light => ctx.set_visuals(egui::Visuals::light()),
    }
}
```

#### Responsive Layout
```rust
fn render_main_ui(&mut self, ctx: &egui::Context) {
    egui::CentralPanel::default().show(ctx, |ui| {
        ui.horizontal(|ui| {
            // Sidebar
            ui.vertical(|ui| {
                ui.set_width(200.0);
                self.render_sidebar(ui);
            });
            
            ui.separator();
            
            // Main content area
            ui.vertical(|ui| {
                match self.active_tab {
                    Tab::QuickDownload => self.quick_download.show(ui),
                    Tab::InstalledScripts => self.installed_scripts.show(ui),
                    // ... other tabs
                }
            });
        });
    });
}
```

#### Progress Visualization
```rust
fn render_progress_bar(ui: &mut egui::Ui, progress: &DownloadProgress) {
    ui.horizontal(|ui| {
        let bar = egui::ProgressBar::new(progress.progress)
            .text(format!("{:.1}%", progress.progress * 100.0));
        ui.add(bar);
        
        ui.label(format!("{}/s", format_bytes(progress.speed as u64)));
        
        if let Some(eta) = progress.eta {
            ui.label(format!("ETA: {}s", eta));
        }
    });
}
```

### Migration Strategy

1. **Phase 1**: Core egui app structure and navigation
2. **Phase 2**: Quick download tab with progress tracking  
3. **Phase 3**: Installed scripts tab and script execution
4. **Phase 4**: Playground tab with code editor
5. **Phase 5**: Download history and settings tabs
6. **Phase 6**: Advanced features (dialogs, toasts, drag-drop)
7. **Phase 7**: Polish and optimization

### Key Differences from Tauri Version

#### Advantages of egui
- Single binary, no web dependencies
- Better performance for desktop UI
- Native file system integration
- Simpler build process
- Better control over UI behavior

#### Challenges to Address
- Code editor implementation (syntax highlighting)
- Complex layouts vs HTML/CSS flexibility
- State management without React patterns
- File drag-and-drop handling
- System integration (notifications, file associations)

### Error Handling and Logging

```rust
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Script execution failed: {0}")]
    ScriptError(String),
    
    #[error("Download failed: {0}")]
    DownloadError(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),
}

pub fn setup_logging() {
    // Configure logging to file and console
    // Integrate with settings.enable_logging
}
```

This context provides everything needed to rebuild ICNX as an egui Rust application while maintaining all core functionality and improving the user experience with a native desktop interface.
