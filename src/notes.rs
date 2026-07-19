use std::path::{Path, PathBuf};
use anyhow::Result;
use pulldown_cmark::{Event, Parser, Tag};
use walkdir::WalkDir;

#[derive(Debug, Clone)]
pub struct Note {
    pub name: String,
    pub path: PathBuf,
    #[allow(dead_code)]
    pub content: String,
    pub links: Vec<String>,
    pub backlinks: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Vault {
    pub path: PathBuf,
    pub notes: Vec<Note>,
}

impl Vault {
    pub fn load(path: &Path) -> Result<Self> {
        let mut notes = Vec::new();

        for entry in WalkDir::new(path)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().map_or(false, |ext| ext == "md"))
        {
            let content = std::fs::read_to_string(entry.path())?;
            let name = entry.path().file_stem().unwrap().to_string_lossy().to_string();
            notes.push(Note {
                name,
                path: entry.path().to_path_buf(),
                content,
                links: vec![],
                backlinks: vec![],
            });
        }

        for i in 0..notes.len() {
            notes[i].links = parse_links(&notes[i].content);
        }

        let mut backlinks: Vec<Vec<String>> = vec![Vec::new(); notes.len()];
        for i in 0..notes.len() {
            for link in &notes[i].links {
                if let Some(j) = notes.iter().position(|n| n.name == *link) {
                    backlinks[j].push(notes[i].name.clone());
                }
            }
        }
        for (i, bl) in backlinks.into_iter().enumerate() {
            notes[i].backlinks = bl;
        }

        Ok(Self {
            path: path.to_path_buf(),
            notes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_wikilinks() {
        let links = parse_links("Hola [[nota-a]] y [[nota-b|alias]] mundo");
        assert_eq!(links, vec!["nota-a", "nota-b"]);
    }

    #[test]
    fn test_parse_markdown_links() {
        let links = parse_links("Mira [esto](nota-c.md) y [esto](nota-d.md)");
        assert!(links.contains(&"nota-c".to_string()));
        assert!(links.contains(&"nota-d".to_string()));
    }

    #[test]
    fn test_parse_mixed_links() {
        let links = parse_links("[[nota-a]] y [link](nota-b.md)");
        assert!(links.contains(&"nota-a".to_string()));
        assert!(links.contains(&"nota-b".to_string()));
    }

    #[test]
    fn test_parse_ignores_urls() {
        let links = parse_links("[link](https://example.com)");
        assert!(links.is_empty());
    }

    #[test]
    fn test_vault_load() {
        let dir = std::env::temp_dir().join("rustsidian-test-vault");
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(dir.join("test-a.md"), "[[test-b]] y [link](test-c.md)").unwrap();
        std::fs::write(dir.join("test-b.md"), "[[test-a]]").unwrap();
        std::fs::write(dir.join("test-c.md"), "normal content").unwrap();

        let vault = Vault::load(&dir).unwrap();
        assert_eq!(vault.notes.len(), 3);

        let a = vault.notes.iter().find(|n| n.name == "test-a").unwrap();
        assert_eq!(a.links, vec!["test-b", "test-c"]);

        let b = vault.notes.iter().find(|n| n.name == "test-b").unwrap();
        assert_eq!(b.links, vec!["test-a"]);
        assert_eq!(b.backlinks, vec!["test-a"]);

        let _ = std::fs::remove_dir_all(&dir);
    }
}

pub fn parse_links(content: &str) -> Vec<String> {
    let mut links = Vec::new();

    let mut pos = 0;
    while pos < content.len() {
        let Some(start) = content[pos..].find("[[") else { break };
        let s = pos + start + 2;
        let Some(end) = content[s..].find("]]") else { break };
        let text = &content[s..s + end];
        let name = text.split('|').next().unwrap_or(text).trim();
        if !name.is_empty() {
            links.push(name.to_string());
        }
        pos = s + end + 2;
    }

    let parser = Parser::new(content);
    for event in parser {
        if let Event::Start(Tag::Link { dest_url, .. }) = event {
            let url = dest_url.to_string();
            if !url.contains("://") && !url.is_empty() {
                links.push(url.trim_end_matches(".md").to_string());
            }
        }
    }

    links
}
