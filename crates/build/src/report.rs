use std::{
    fmt::Write,
    path::{Component, Path, PathBuf},
};

/// One thing to fix.
pub struct Finding {
    /// Relative to the shop's folder.
    pub path: String,
    /// `None` if the problem is the file or folder itself.
    pub line: Option<usize>,
    pub message: String,
    pub help: String,
}

#[derive(Default)]
pub struct Report {
    pub products: usize,
    pub findings: Vec<Finding>,
}

impl Report {
    pub fn add(
        &mut self,
        path: impl Into<String>,
        message: impl Into<String>,
        help: impl Into<String>,
    ) {
        self.findings.push(Finding {
            path: path.into(),
            line: None,
            message: message.into(),
            help: help.into(),
        });
    }

    pub fn to_text(&self, folder: &Path) -> String {
        let mut text = String::new();
        for finding in &self.findings {
            let path = one_line(&display_path(folder, &finding.path));
            let line = finding.line.map(|line| format!(", line {line}"));
            let _ = writeln!(text, "{path}{}", line.unwrap_or_default());
            let _ = writeln!(text, "  {}", one_line(&finding.message));
            let _ = writeln!(text, "  {}\n", one_line(&finding.help));
        }
        let products = count(self.products, "product");
        let _ = if self.findings.is_empty() {
            writeln!(text, "Checked {products}. Everything is fine.")
        } else {
            let problems = count(self.findings.len(), "problem");
            writeln!(text, "Checked {products}. Found {problems} to fix.")
        };
        text
    }

    /// GitHub Actions commands that show each problem on its line in the pull request.
    ///
    /// GitHub needs paths relative to the repository, which is at `root`.
    pub fn to_annotations(&self, folder: &Path, root: Option<&Path>) -> String {
        let in_repository = root
            .and_then(|root| root.canonicalize().ok())
            .zip(folder.canonicalize().ok())
            .and_then(|(root, folder)| folder.strip_prefix(root).ok().map(Path::to_owned));
        let folder = in_repository.as_deref().unwrap_or(folder);

        let mut text = String::new();
        for finding in &self.findings {
            let path = escape_property(&display_path(folder, &finding.path));
            let line = finding.line.unwrap_or(1);
            let message = escape_message(&format!("{}\n{}", finding.message, finding.help));
            let _ = writeln!(text, "::error file={path},line={line}::{message}");
        }
        text
    }
}

fn display_path(folder: &Path, path: &str) -> String {
    let path: PathBuf = folder
        .join(path)
        .components()
        .filter(|part| *part != Component::CurDir)
        .collect();
    path.display().to_string()
}

/// Keeps text from a shop's files on one line. Otherwise it could imitate other output, such as
/// GitHub Actions commands.
pub fn one_line(text: &str) -> String {
    text.replace(char::is_control, " ")
}

fn escape_message(text: &str) -> String {
    text.replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

fn escape_property(text: &str) -> String {
    escape_message(text).replace(':', "%3A").replace(',', "%2C")
}

pub fn count(number: usize, noun: &str) -> String {
    let plural = if number == 1 { "" } else { "s" };
    format!("{number} {noun}{plural}")
}
