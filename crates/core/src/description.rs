use std::ops::Range;

use pulldown_cmark::{
    Event, HeadingLevel, LinkType, Options, Parser, Tag, TagEnd, html::push_html,
};

use crate::{Problem, suggest::closest};

/// Where a text comes from, for explaining problems in it.
pub(crate) struct Source {
    pub text: &'static str,
    pub folder: &'static str,
}

pub(crate) const DESCRIPTION: Source = Source {
    text: "the description",
    folder: "the product's folder",
};

/// Turns a product's description into HTML.
///
/// `image` returns the HTML for an image, given its path in the product's folder and its alt text.
/// The description must come from a valid [`Product`](crate::Product).
pub fn render(markdown: &str, image: impl Fn(&str, &str) -> String) -> String {
    // The product's name is the page's only main heading.
    to_html(markdown, one_lower, image)
}

pub(crate) fn to_html(
    markdown: &str,
    heading: impl Fn(HeadingLevel) -> HeadingLevel,
    image: impl Fn(&str, &str) -> String,
) -> String {
    let mut parser = Parser::new_ext(markdown, Options::empty());
    let mut events = Vec::new();
    while let Some(event) = parser.next() {
        events.push(match event {
            Event::Start(Tag::Image { dest_url, .. }) => {
                let alt = read_alt(&mut parser);
                Event::InlineHtml(image(&image_path(&dest_url), &alt).into())
            }
            Event::Start(Tag::Heading {
                level,
                id,
                classes,
                attrs,
            }) => Event::Start(Tag::Heading {
                level: heading(level),
                id,
                classes,
                attrs,
            }),
            Event::End(TagEnd::Heading(level)) => Event::End(TagEnd::Heading(heading(level))),
            other => other,
        });
    }
    let mut html = String::new();
    push_html(&mut html, events.into_iter());
    html
}

/// Reads up to the end of an image and returns the text inside it.
fn read_alt<'a>(events: &mut impl Iterator<Item = Event<'a>>) -> String {
    let mut alt = String::new();
    let mut depth = 1;
    for event in events {
        match event {
            Event::Start(_) => depth += 1,
            Event::End(_) => depth -= 1,
            Event::Text(text) | Event::Code(text) => alt.push_str(&text),
            Event::SoftBreak | Event::HardBreak => alt.push(' '),
            _ => {}
        }
        if depth == 0 {
            break;
        }
    }
    alt
}

fn one_lower(level: HeadingLevel) -> HeadingLevel {
    match level {
        HeadingLevel::H1 => HeadingLevel::H2,
        HeadingLevel::H2 => HeadingLevel::H3,
        HeadingLevel::H3 => HeadingLevel::H4,
        HeadingLevel::H4 => HeadingLevel::H5,
        HeadingLevel::H5 | HeadingLevel::H6 => HeadingLevel::H6,
    }
}

/// Finds raw HTML, broken images and links that don't work in a text.
///
/// `first_line` is the line of the file that the text starts on.
pub(crate) fn check(
    markdown: &str,
    first_line: usize,
    images: &[String],
    source: &Source,
) -> Vec<Problem> {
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
                        format!("HTML is not allowed in {}", source.text),
                        "Use Markdown instead, for example **bold** or [link](https://example.com)",
                    ));
                }
                understood.push(range);
            }
            Event::Code(_) | Event::Start(Tag::CodeBlock(_)) => understood.push(range),
            Event::Start(Tag::Image { dest_url, .. }) => {
                if let Err((message, help)) = check_image(&dest_url, images, source) {
                    problems.push(Problem::new(line_at(range.start), message, help));
                }
                understood.push(range);
            }
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                ..
            }) if link_type != LinkType::Email => {
                if let Err((message, help)) = check_link(&dest_url) {
                    problems.push(Problem::new(line_at(range.start), message, help));
                }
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

fn check_link(url: &str) -> Result<(), (String, String)> {
    // Browsers ignore these characters, so they could hide the kind of link.
    let url = url.replace(|c: char| c.is_control() || c.is_whitespace(), "");
    let start = url.split(['/', '?', '#']).next().unwrap_or_default();
    let scheme = start.split_once(':').map(|(scheme, _)| scheme);
    match scheme.map(str::to_ascii_lowercase).as_deref() {
        Some("http" | "https" | "mailto" | "tel") => Ok(()),
        Some(_) => Err((
            "This kind of link can't be used".into(),
            "Links can start with https://, mailto: or tel:".into(),
        )),
        None if url.starts_with(['/', '#']) => Ok(()),
        None => Err((
            format!("The link to \"{url}\" doesn't work"),
            "Start it with https:// for another website, or with / for a page of this shop, \
             for example /blue-mug"
                .into(),
        )),
    }
}

/// The path of an image in the product's folder.
fn image_path(url: &str) -> String {
    let path = decode_percent(url);
    path.strip_prefix("./").unwrap_or(&path).to_owned()
}

fn check_image(url: &str, images: &[String], source: &Source) -> Result<(), (String, String)> {
    let is_remote = url.contains("://") || url.starts_with("//") || url.starts_with("data:");
    if is_remote {
        return Err((
            "Images from other websites can't be used".into(),
            format!(
                "Upload the image to {} and use its file name",
                source.folder
            ),
        ));
    }

    let path = image_path(url);
    let path = path.as_str();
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
        || {
            format!(
                "Upload it to {}, or remove it from {}",
                source.folder, source.text
            )
        },
        |image| format!("Did you mean \"{image}\"?"),
    );
    let message = format!("There is no image called \"{path}\" in {}", source.folder);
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
        check(markdown, 10, &images, &DESCRIPTION)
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
    fn renders_images_and_headings() {
        let markdown = "# Care & use\n\n![A *blue*\nmug](./size%20chart.jpg) <me@example.com>";
        let html = render(markdown, |path, alt| format!("[{path}|{alt}]"));
        assert_eq!(
            html,
            "<h2>Care &amp; use</h2>\n<p>[size chart.jpg|A blue mug] \
             <a href=\"mailto:me@example.com\">me@example.com</a></p>\n"
        );
    }

    #[test]
    fn reports_links_that_do_not_work() {
        for link in [
            "https://example.com/a:b",
            "HTTP://example.com",
            "mailto:me@example.com",
            "tel:+123",
            "/blue-mug",
            "#care",
        ] {
            assert_eq!(lines_and_messages(&format!("[x]({link})")), [], "{link}");
        }
        for (link, message) in [
            ("javascript:alert(1)", "kind of link"),
            ("<java&#9;script:alert(1)>", "kind of link"),
            ("&#1;JavaScript:alert(1)", "kind of link"),
            ("data:text/html,x", "kind of link"),
            ("www.example.com", "\"www.example.com\" doesn't work"),
            ("other.md", "\"other.md\" doesn't work"),
            ("", "\"\" doesn't work"),
        ] {
            let found = lines_and_messages(&format!("Text\n[x]({link})"));
            assert_eq!(found.len(), 1, "{link}: {found:?}");
            assert_eq!(found[0].0, 11, "{link}");
            assert!(found[0].1.contains(message), "{link}: {}", found[0].1);
        }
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
