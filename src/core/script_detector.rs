use std::fs;
use std::path::PathBuf;
use url::Url;

#[derive(Debug, Clone)]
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
    pub dir: String,
}

pub struct ScriptDetector {
    pub scripts: Vec<ScriptInfo>,
}

impl ScriptDetector {
    pub fn new() -> Result<Self, String> {
        let scripts = Self::load_scripts()?;
        Ok(Self { scripts })
    }

    fn load_scripts() -> Result<Vec<ScriptInfo>, String> {
        let scripts_dir = PathBuf::from("scripts");
        
        if !scripts_dir.exists() {
            return Ok(vec![]);
        }
        
        let mut scripts = Vec::new();
        
        match fs::read_dir(&scripts_dir) {
            Ok(entries) => {
                for entry in entries {
                    if let Ok(entry) = entry {
                        let path = entry.path();
                        if path.is_dir() {
                            let manifest_path = path.join("manifest.json");
                            if manifest_path.exists() {
                                match fs::read_to_string(&manifest_path) {
                                    Ok(content) => {
                                        if content.trim().is_empty() {
                                            eprintln!("Warning: Empty manifest file: {}", manifest_path.display());
                                            continue;
                                        }
                                        match serde_json::from_str::<serde_json::Value>(&content) {
                                            Ok(manifest) => {
                                                let script_info = ScriptInfo {
                                                    name: manifest["name"].as_str().unwrap_or("Unknown").to_string(),
                                                    description: manifest["description"].as_str().unwrap_or("").to_string(),
                                                    version: manifest["version"].as_str().unwrap_or("0.1.0").to_string(),
                                                    author: manifest["author"].as_str().unwrap_or("Unknown").to_string(),
                                                    category: manifest["category"].as_str().map(|s| s.to_string()),
                                                    tags: manifest["tags"].as_array()
                                                        .map(|arr| arr.iter()
                                                            .filter_map(|v| v.as_str())
                                                            .map(|s| s.to_string())
                                                            .collect()),
                                                    icon: manifest["icon"].as_str().map(|s| s.to_string()),
                                                website: manifest["website"].as_str().map(|s| s.to_string()),
                                                supported_domains: manifest["supportedDomains"].as_array()
                                                    .map(|arr| arr.iter()
                                                        .filter_map(|v| v.as_str())
                                                        .map(|s| s.to_string())
                                                        .collect()),
                                                    dir: path.file_name().unwrap_or_default().to_string_lossy().to_string(),
                                                };
                                                println!("Loaded script: {} with domains: {:?}", script_info.name, script_info.supported_domains);
                                                scripts.push(script_info);
                                            }
                                            Err(e) => {
                                                eprintln!("Error parsing manifest JSON {}: {}", manifest_path.display(), e);
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        eprintln!("Error reading manifest {}: {}", manifest_path.display(), e);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Err(e) => return Err(format!("Failed to read scripts directory: {}", e)),
        }
        
        println!("Total scripts loaded: {}", scripts.len());
        Ok(scripts)
    }

    pub fn detect_scripts_for_url(&self, url: &str) -> Vec<ScriptInfo> {
        let parsed_url = match Url::parse(url) {
            Ok(url) => url,
            Err(_) => return vec![],
        };

        let host = match parsed_url.host_str() {
            Some(host) => host,
            None => return vec![],
        };

        let mut matching_scripts = Vec::new();

        for script in &self.scripts {
            if let Some(ref supported_domains) = script.supported_domains {
                for domain in supported_domains {
                    if Self::domain_matches(host, domain) {
                        matching_scripts.push(script.clone());
                        break; // Only add the script once even if multiple domains match
                    }
                }
            }
        }

        // Sort by priority: exact matches first, then partial matches
        matching_scripts.sort_by(|a, b| {
            let a_exact = a.supported_domains.as_ref()
                .map(|domains| domains.iter().any(|d| d == host))
                .unwrap_or(false);
            let b_exact = b.supported_domains.as_ref()
                .map(|domains| domains.iter().any(|d| d == host))
                .unwrap_or(false);
            
            match (a_exact, b_exact) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => a.name.cmp(&b.name), // Alphabetical if same priority
            }
        });

        matching_scripts
    }

    fn domain_matches(host: &str, pattern: &str) -> bool {
        // Exact match
        if host == pattern {
            return true;
        }

        // Subdomain match (e.g., "example.com" matches "subdomain.example.com")
        if pattern.starts_with('.') {
            return host.ends_with(pattern);
        }

        // Allow pattern to match subdomains of host
        if host.ends_with(&format!(".{}", pattern)) {
            return true;
        }

        // Wildcard support (e.g., "*.example.com")
        if pattern.starts_with("*.") {
            let base_domain = &pattern[2..];
            return host == base_domain || host.ends_with(&format!(".{}", base_domain));
        }

        false
    }

    pub fn refresh(&mut self) -> Result<(), String> {
        self.scripts = Self::load_scripts()?;
        Ok(())
    }

    pub fn get_all_scripts(&self) -> &[ScriptInfo] {
        &self.scripts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_domain_matching() {
        assert!(ScriptDetector::domain_matches("example.com", "example.com"));
        assert!(ScriptDetector::domain_matches("sub.example.com", "*.example.com"));
        assert!(ScriptDetector::domain_matches("example.com", "*.example.com"));
        assert!(ScriptDetector::domain_matches("sub.example.com", "example.com"));
        assert!(!ScriptDetector::domain_matches("other.com", "example.com"));
        assert!(!ScriptDetector::domain_matches("notexample.com", "example.com"));
    }

    #[test]
    fn test_url_parsing() {
        let detector = ScriptDetector { scripts: vec![] };
        let scripts = detector.detect_scripts_for_url("https://example.com/path");
        assert_eq!(scripts.len(), 0); // No scripts loaded in test
    }
}
