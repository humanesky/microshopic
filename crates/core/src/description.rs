use std::ops::Range;

use pulldown_cmark::{Event, Options, Parser, Tag};

use crate::{Problem, suggest::closest};

/// Finds raw HTML and broken images in a product's description.
///
/// `first_line` is the line of the file that the description starts on.
pub(crate) fn check(markdown: &str, first_line: usize, images: &[String]) -> Vec<Problem> {
    let line_at = |offset: usize| {
        let before = markdown.bytes().take(offset);
        first_line + before.filter(|byte| *byte == b'\n').count()
    };
    let mut problems: Vec<Problem> = Vec::new();
    let mut last_html_line = None;
    // Where "![" is either a real image or just text.
    let mut understood: Vec<Range<usize>> = Vec::new();

    for (event, range) in Parser::new_ext(markdown, Options::empty()).into_offset_iter() {
        match event {
            Event::Start(Tag::HtmlBlock) | Event::InlineHtml(_) => {
                let line = line_at(range.start);
                if last_html_line != Some(line) {
                    last_html_line = Some(line);
                    problems.push(Problem::new(
                        line,
                        "HTML is not allowed in the description",
                        "Use Markdown instead, for example **bold** or [link](https://example.com)",
                    ));
                }
                understood.push(range);
            }
            Event::Code(_) | Event::Start(Tag::CodeBlock(_)) => understood.push(range),
            Event::Start(Tag::Image { dest_url, .. }) => {
                if let Err((message, help)) = check_image(&dest_url, images) {
                    problems.push(Problem::new(line_at(range.start), message, help));
                }
                understood.push(range);
            }
            _ => {}
        }
    }

    for (offset, _) in markdown.match_indices("![") {
        // Two backslashes are an escaped backslash, so only an odd number escapes the "!".
        let before = markdown.as_bytes().iter().take(offset).rev();
        let is_escaped = before.take_while(|byte| **byte == b'\\').count() % 2 == 1;
        if !is_escaped && !understood.iter().any(|range| range.contains(&offset)) {
            problems.push(Problem::new(
                line_at(offset),
                "This image can't be read",
                "Write it like this: ![What it shows](photo.jpg). If the file name has spaces, \
                 put it between < and >: ![What it shows](<my photo.jpg>)",
            ));
        }
    }
    problems
}

fn check_image(url: &str, images: &[String]) -> Result<(), (String, String)> {
    let is_remote = url.contains("://") || url.starts_with("//") || url.starts_with("data:");
    if is_remote {
        return Err((
            "Images from other websites can't be used".into(),
            "Upload the image to the product's folder and use its file name".into(),
        ));
    }

    let path = decode_percent(url);
    let path = path.strip_prefix("./").unwrap_or(&path);
    if images.iter().any(|image| image == path) {
        return Ok(());
    }

    let file_name = |path: &str| path.rsplit('/').next().unwrap_or(path).to_lowercase();
    let same_name = images
        .iter()
        .find(|image| file_name(image) == file_name(path))
        .map(String::as_str);
    let known: Vec<&str> = images.iter().map(String::as_str).collect();
    let help = same_name.or_else(|| closest(path, &known)).map_or_else(
        || "Upload it to the product's folder, or remove it from the description".to_owned(),
        |image| format!("Did you mean \"{image}\"?"),
    );
    let message = format!("There is no image called \"{path}\" in the product's folder");
    Err((message, help))
}

/// Decodes `%20` and the like. Leaves anything invalid as it is.
fn decode_percent(url: &str) -> String {
    let mut bytes = Vec::with_capacity(url.len());
    let mut rest = url.as_bytes();
    while let Some((&first, after)) = rest.split_first() {
        let decoded = (first == b'%')
            .then(|| after.split_at_checked(2))
            .flatten()
            .filter(|(hex, _)| hex.iter().all(u8::is_ascii_hexdigit))
            .and_then(|(hex, after)| {
                let hex = std::str::from_utf8(hex).ok()?;
                Some((u8::from_str_radix(hex, 16).ok()?, after))
            });
        let (byte, after) = decoded.unwrap_or((first, after));
        bytes.push(byte);
        rest = after;
    }
    String::from_utf8(bytes).unwrap_or_else(|_| url.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines_and_messages(markdown: &str) -> Vec<(usize, String, String)> {
        let images = ["main.jpg", "size chart.jpg", "details/Handle.JPG"].map(String::from);
        check(markdown, 10, &images)
            .into_iter()
            .map(|problem| (problem.line, problem.message, problem.help))
            .collect()
    }

    #[test]
    fn accepts_markdown_and_existing_images() {
        let markdown = "# Title\n\n**Bold** & <https://example.com> I <3 mugs, 5 < 6\n\n\
            ![Front](main.jpg) ![Front](./main.jpg) ![Chart](<size chart.jpg>)\n\
            ![Chart](size%20chart.jpg) ![Handle](details/Handle.JPG \"Title\")\n\n\
            `<b>` and `![x](y)` and \\![x]\n\n    <code> ![x]\n\n\
            ![Front](main.jpg \"Use ![ for an image\")\n";
        assert_eq!(lines_and_messages(markdown), []);
    }

    #[test]
    fn reports_html_once_per_line() {
        let found =
            lines_and_messages("Some <b>bold</b> text\n\n<div>\nBlock\n</div>\n\n<!-- x -->");
        let lines: Vec<usize> = found.iter().map(|(line, ..)| *line).collect();
        assert_eq!(lines, [10, 12, 16]);
        assert!(found.iter().all(|(_, message, _)| message.contains("HTML")));
    }

    #[test]
    fn reports_broken_images() {
        for (markdown, message, help) in [
            (
                "![x](mian.jpg)",
                "no image called \"mian.jpg\"",
                "Did you mean \"main.jpg\"?",
            ),
            (
                "![x](Main.JPG)",
                "no image called",
                "Did you mean \"main.jpg\"?",
            ),
            (
                "![x](handle.jpg)",
                "no image called",
                "Did you mean \"details/Handle.JPG\"?",
            ),
            ("![x](other.png)", "no image called", "Upload it"),
            ("![x](../mug/main.png)", "no image called", "Upload it"),
            ("![x]()", "no image called", "Upload it"),
            (
                "![x](https://example.com/a.jpg)",
                "other websites",
                "Upload the image",
            ),
            ("![x](size chart.jpg)", "can't be read", "between < and >"),
            ("![x] (main.jpg)", "can't be read", "Write it like this"),
            ("![x", "can't be read", "Write it like this"),
            (
                "\\\\![x](size chart.jpg)",
                "can't be read",
                "between < and >",
            ),
        ] {
            let found = lines_and_messages(&format!("Text\n{markdown}\n"));
            assert_eq!(found.len(), 1, "{markdown}: {found:?}");
            assert_eq!(found[0].0, 11, "{markdown}");
            assert!(found[0].1.contains(message), "{markdown}: {}", found[0].1);
            assert!(found[0].2.contains(help), "{markdown}: {}", found[0].2);
        }
    }
}
