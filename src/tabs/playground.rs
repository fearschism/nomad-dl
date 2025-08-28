use eframe::egui;
use serde_json::json;
use tokio::sync::mpsc;

use crate::core::model::{DownloadItem, EmitPayload};
use crate::core::runtime::JsEngine;
use crate::events::{AppEvent, ToastLevel};
use crate::theme::Icons;

pub struct PlaygroundTab {
    code: String,
    output: String,
    is_running: bool,
    event_sender: mpsc::UnboundedSender<AppEvent>,
    scrape_items: Vec<DownloadItem>,
    url: String,                 // URL input for onResolve function
    ctx_options: String,         // JSON string for ctx object options
    console_output: Vec<String>, // Console output from script execution
}

impl PlaygroundTab {
    pub fn new(event_sender: mpsc::UnboundedSender<AppEvent>) -> Self {
        Self {
            code: DEFAULT_CODE.to_string(),
            output: String::new(),
            is_running: false,
            event_sender,
            scrape_items: Vec::new(),
            url: "https://example.com".to_string(), // Default test URL with actual HTML links
            ctx_options: r#"{"userAgent": "ICNX-Playground/1.0", "timeout": 30}"#.to_string(), // Default options
            console_output: Vec::new(), // Initialize empty console output
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, _ctx: &egui::Context) {
        ui.vertical(|ui| {
            // Header and toolbar - fixed height
            ui.heading(format!("{} JavaScript Playground", Icons::PLAYGROUND));
            ui.separator();

            // Input section - URL and Context Options
            ui.horizontal(|ui| {
                ui.label("URL:");
                ui.text_edit_singleline(&mut self.url);
            });

            ui.horizontal(|ui| {
                ui.label("Context (JSON):");
                ui.text_edit_singleline(&mut self.ctx_options);
            });

            ui.separator();

            // Toolbar
            ui.horizontal(|ui| {
                let can_run = !self.is_running && !self.code.trim().is_empty();

                if ui
                    .add_enabled(can_run, egui::Button::new(format!("{} Run", Icons::PLAY)))
                    .clicked()
                {
                    self.run_code();
                }

                if ui.button(format!("{} Clear", Icons::DELETE)).clicked() {
                    self.code.clear();
                    self.output.clear();
                    self.scrape_items.clear();
                }

                if ui.button(format!("{} Reset", Icons::REFRESH)).clicked() {
                    self.code = DEFAULT_CODE.to_string();
                    self.output.clear();
                    self.scrape_items.clear();
                }

                if self.is_running {
                    ui.spinner();
                    ui.label("Running...");
                }
            });

            ui.separator();

            // Main content area - use all remaining height with proper allocation
            ui.allocate_ui_with_layout(
                egui::Vec2::new(ui.available_width(), ui.available_height()),
                egui::Layout::left_to_right(egui::Align::TOP),
                |ui| {
                    // Code editor panel - left side (50% width)
                    ui.allocate_ui_with_layout(
                        egui::Vec2::new(ui.available_width() * 0.5, ui.available_height()),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            ui.label("JavaScript Code:");

                            // Use remaining height for code editor
                            let remaining_height = ui.available_height() - 5.0; // Small margin
                            egui::ScrollArea::vertical()
                                .id_source("playground_code_editor")
                                .auto_shrink([false, false])
                                .max_height(remaining_height)
                                .show(ui, |ui| {
                                    ui.add(
                                        egui::TextEdit::multiline(&mut self.code)
                                            .font(egui::TextStyle::Monospace)
                                            .code_editor()
                                            .desired_rows(40)
                                            .desired_width(f32::INFINITY),
                                    );
                                });
                        },
                    );

                    ui.separator();

                    // Output panel - right side (remaining width)
                    ui.allocate_ui_with_layout(
                        egui::Vec2::new(ui.available_width(), ui.available_height()),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            ui.label("Output:");

                            if !self.scrape_items.is_empty() || !self.console_output.is_empty() {
                                // Split output and other content vertically
                                let output_height = (ui.available_height() - 30.0) * 0.4;
                                let console_height = (ui.available_height() - 30.0) * 0.3;
                                let items_height = (ui.available_height() - 30.0) * 0.3;

                                // Output section (40% of available height)
                                if !self.output.is_empty() {
                                    ui.label("Script Output:");
                                    egui::ScrollArea::vertical()
                                        .id_source("playground_output")
                                        .auto_shrink([false, false])
                                        .max_height(output_height)
                                        .show(ui, |ui| {
                                            ui.add(
                                                egui::TextEdit::multiline(&mut self.output)
                                                    .font(egui::TextStyle::Monospace)
                                                    .desired_rows(10)
                                                    .desired_width(f32::INFINITY),
                                            );
                                        });
                                    ui.separator();
                                }

                                // Console output section (30% of available height)
                                if !self.console_output.is_empty() {
                                    ui.label("Console Output:");
                                    egui::ScrollArea::vertical()
                                        .id_source("playground_console")
                                        .auto_shrink([false, false])
                                        .max_height(console_height)
                                        .show(ui, |ui| {
                                            let console_text = self.console_output.join("\n");
                                            ui.add(
                                                egui::TextEdit::multiline(
                                                    &mut console_text.clone(),
                                                )
                                                .font(egui::TextStyle::Monospace)
                                                .desired_rows(8)
                                                .desired_width(f32::INFINITY),
                                            );
                                        });
                                    ui.separator();
                                }

                                // Scraped items section (30% of available height)
                                if !self.scrape_items.is_empty() {
                                    ui.label("Scraped Items:");
                                    egui::ScrollArea::vertical()
                                        .id_source("playground_scraped_items")
                                        .auto_shrink([false, false])
                                        .max_height(items_height)
                                        .show(ui, |ui| {
                                            for (i, item) in self.scrape_items.iter().enumerate() {
                                                ui.horizontal(|ui| {
                                                    ui.label(format!("{}.", i + 1));
                                                    ui.label(&item.url);
                                                    if let Some(filename) = &item.filename {
                                                        ui.label(format!("({})", filename));
                                                    }
                                                });
                                            }
                                        });
                                }
                            } else {
                                // Use full height for output when no other content
                                let output_height = ui.available_height() - 5.0; // Small margin
                                egui::ScrollArea::vertical()
                                    .id_source("playground_output")
                                    .auto_shrink([false, false])
                                    .max_height(output_height)
                                    .show(ui, |ui| {
                                        if !self.output.is_empty() {
                                            ui.add(
                                                egui::TextEdit::multiline(&mut self.output)
                                                    .font(egui::TextStyle::Monospace)
                                                    .desired_rows(30)
                                                    .desired_width(f32::INFINITY),
                                            );
                                        } else {
                                            ui.label(
                                                "Click 'Run Code' to execute your JavaScript...",
                                            );
                                        }
                                    });
                            }
                        },
                    );
                },
            );
        });
    }

    fn run_code(&mut self) {
        self.is_running = true;
        self.output.clear();
        self.scrape_items.clear();
        self.console_output.clear();

        let code = self.code.clone();
        let url = self.url.clone();
        let ctx_options = self.ctx_options.clone();
        let sender = self.event_sender.clone();

        // Run JavaScript execution in a separate thread to avoid blocking the UI
        std::thread::spawn(move || {
            let result = Self::execute_javascript(code, url, ctx_options, sender.clone());

            match result {
                Ok((output, console_logs)) => {
                    // Send execution completion event
                    let _ = sender.send(AppEvent::PlaygroundExecutionComplete {
                        output,
                        console_logs,
                    });
                    let _ = sender.send(AppEvent::ShowToast {
                        message: "Script executed successfully".to_string(),
                        level: ToastLevel::Success,
                    });
                }
                Err(error) => {
                    let _ = sender.send(AppEvent::ShowToast {
                        message: format!("Script execution failed: {}", error),
                        level: ToastLevel::Error,
                    });
                }
            }
        });

        self.output = "Script is running...".to_string();
    }

    fn execute_javascript(
        code: String,
        url: String,
        ctx_options: String,
        event_sender: mpsc::UnboundedSender<AppEvent>,
    ) -> Result<(String, Vec<String>), String> {
        // Parse context options
        let ctx_json = match serde_json::from_str::<serde_json::Value>(&ctx_options) {
            Ok(json) => json,
            Err(e) => {
                return Err(format!("Invalid context JSON: {}", e));
            }
        };

        // Create options object with URL and context
        let mut options = json!({
            "inputUrl": url,
        });

        // Merge ctx_options into the options object
        if let serde_json::Value::Object(ctx_map) = ctx_json {
            if let serde_json::Value::Object(ref mut options_map) = options {
                for (key, value) in ctx_map {
                    options_map.insert(key, value);
                }
            }
        }

        // Create JS engine
        let engine = match JsEngine::new(Some(event_sender)) {
            Ok(engine) => engine,
            Err(e) => return Err(format!("Failed to create JS engine: {}", e)),
        };

        // Execute the script and get console output
        match engine.execute_script_and_get_output("playground", &code, Some(options)) {
            Ok((emit_result, console_output)) => {
                let output_msg = if let Some(result) = emit_result {
                    format!(
                        "Execution completed!\nDirectory: {:?}\nItems: {}",
                        result.dir,
                        result.items.len()
                    )
                } else {
                    "Script executed successfully (no result emitted)".to_string()
                };
                Ok((output_msg, console_output))
            }
            Err(e) => Err(format!("Execution error: {}", e)),
        }
    }

    pub fn handle_scrape_item(&mut self, item: DownloadItem) {
        self.scrape_items.push(item);
    }

    pub fn handle_scrape_done(&mut self, payload: EmitPayload) {
        self.output = format!(
            "Scrape completed!\nDirectory: {:?}\nItems: {}",
            payload.dir,
            payload.items.len()
        );
        self.scrape_items.extend(payload.items);
        self.is_running = false;
    }

    pub fn handle_execution_complete(&mut self, output: String, console_logs: Vec<String>) {
        self.output = output;
        self.console_output = console_logs;
        self.is_running = false;
    }
}

const DEFAULT_CODE: &str = r#"// JavaScript Playground - ICNX Scraping Script
// You can use either onResolve(url, ctx) or main(options) patterns

// Method 1: Using onResolve function (recommended)
async function onResolve(url, ctx) {
  console.log('🚀 Starting scrape for URL:', url);
  console.info('📋 Context options:', ctx);
  
  try {
    // Fetch the webpage using icnx.dom.fetch
    console.log('📥 Fetching HTML content...');
    const html = await icnx.dom.fetch(url);
    
    if (!html) {
      console.error('❌ Failed to fetch HTML content');
      return;
    }
    
    console.log(`✅ Fetched ${html.length} characters of HTML`);
    
    // Select elements using CSS selectors
    console.log('🔍 Searching for links...');
    const links = await icnx.dom.select(html, 'a[href]');
    console.log(`📊 Found ${links.length} links on the page`);
    
    if (links.length === 0) {
      console.warn('⚠️  No links found on this page');
    }
    
    // Process and log each link
    const items = links.slice(0, 10).map((link, index) => {
      const href = link.attrs.href || '#';
      const text = (link.text || 'Untitled Link').trim();
      
      console.debug(`🔗 Link ${index + 1}: ${text} -> ${href}`);
      
      return {
        url: href.startsWith('http') ? href : new URL(href, url).toString(),
        filename: `link_${index + 1}.html`,
        title: text,
        type: 'webpage',
        headers: {
          'User-Agent': ctx.userAgent || 'ICNX-Playground/1.0',
          'Referer': url
        }
      };
    });
    
    // Emit scraped items
    if (items.length > 0) {
      icnx.emit({
        dir: 'playground_links',
        items: items
      });
      console.log(`🎉 Successfully scraped ${items.length} items!`);
    } else {
      console.warn('⚠️  No valid items to emit');
    }
    
  } catch (error) {
    console.error('💥 Error in onResolve:', error.message || error);
  }
}

// Method 2: Using main function (alternative)
/*
async function main(options) {
  const url = options.inputUrl || 'https://example.com';
  console.log('🔧 Using main() function with options:', options);
  
  try {
    const html = await icnx.dom.fetch(url);
    const items = [{
      url: url,
      filename: 'fetched_content.html',
      title: 'Fetched Content',
      type: 'document',
      headers: { 'User-Agent': options.userAgent || 'ICNX/1.0' }
    }];
    
    icnx.emit({ dir: 'playground', items });
    console.log('✅ Main function completed');
  } catch (error) {
    console.error('❌ Error in main:', error);
  }
}
*/

// The script will automatically run onResolve(url, ctx) if defined,
// otherwise it will fall back to main(options)
"#;
