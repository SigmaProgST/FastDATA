use std::{env, fs, path::PathBuf};
#[derive(Debug, Clone)]
pub struct Config {
    pub path_database: PathBuf,
    pub driver: String,
    pub language: String,
    /// Files or folders where the CLI looks for models.
    pub model_paths: Vec<PathBuf>,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            path_database: "./database/app.db".into(),
            driver: "sqlite".into(),
            language: "en".into(),
            model_paths: vec!["src".into()],
        }
    }
}
impl Config {
    pub fn load() -> crate::Result<Self> {
        let path = env::var_os("FASTDATA_CONFIG")
            .map(PathBuf::from)
            .unwrap_or_else(|| "fastdata.toml".into());
        let raw = match fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(format!(
                    "no se encontró {}; ejecuta primero `fastdata init`",
                    path.display()
                )
                .into());
            }
            Err(e) => return Err(e.into()),
        };
        let mut c = Self::default();
        let mut section = "";
        let mut lines = raw.lines().enumerate();
        while let Some((i, line)) = lines.next() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = &line[1..line.len() - 1];
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                return Err(format!("fastdata.toml:{} sintaxis inválida", i + 1).into());
            };
            if (section, k.trim()) == ("models", "paths") {
                // The list may span several lines.
                let mut list = v.trim().to_string();
                while !list.ends_with(']') {
                    let Some((_, next)) = lines.next() else { break };
                    list.push_str(next.split('#').next().unwrap_or("").trim());
                }
                let Some(items) = list.strip_prefix('[').and_then(|l| l.strip_suffix(']')) else {
                    return Err("fastdata.toml: [models] paths debe ser una lista".into());
                };
                c.model_paths = items
                    .split(',')
                    .map(|p| p.trim().trim_matches('"').trim_matches('\''))
                    .filter(|p| !p.is_empty())
                    .map(PathBuf::from)
                    .collect();
                continue;
            }
            let v = v.trim().trim_matches('"').trim_matches('\'');
            match (section, k.trim()) {
                ("database", "path_database") => c.path_database = v.into(),
                ("database", "driver") => c.driver = v.into(),
                ("project", "language") => c.language = v.into(),
                _ => {}
            }
        }
        if c.driver != "sqlite" {
            return Err(format!("driver '{}' no soportado; use sqlite", c.driver).into());
        }
        Ok(c)
    }
    /// Fails unless the configuration file exists and is valid.
    /// Every entry point that touches the project or a database calls this first.
    pub(crate) fn require() -> crate::Result<()> {
        Self::load().map(|_| ())
    }
    pub fn write_default() -> crate::Result<()> {
        fs::write(
            "fastdata.toml",
            "[database]\npath_database = \"./database/app.db\"\ndriver = \"sqlite\"\n\n[project]\nlanguage = \"es\"\n\n[models]\n# Carpetas o archivos donde están tus modelos.\npaths = [\"src\"]\n",
        )?;
        Ok(())
    }
}
