use pulldown_cmark::{Event, HeadingLevel, Parser, Tag};

use crate::{
    Problem,
    description::{Source, check, to_html},
};

const PAGE: Source = Source {
    text: "a page",
    folder: "the pages folder",
};

/// Finds everything that's wrong with a page such as `about.md`.
///
/// `images` are the file names of the images next to it.
pub fn check_page(source: &str, images: &[String]) -> Vec<Problem> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let first = source
        .lines()
        .enumerate()
        .find(|(_, l)| !l.trim().is_empty());
    match first {
        None => vec![Problem::new(1, "This page is empty", "Write its text here")],
        Some((index, line)) if line.trim() == "+++" => vec![Problem::new(
            index + 1,
            "Pages don't have settings",
            "Remove both +++ lines and everything between them",
        )],
        Some(_) => check(source, 1, images, &PAGE),
    }
}

/// Turns a page into HTML. Adds `title` as the main heading if the page doesn't have one.
///
/// `image` returns the HTML for an image, given its file name and its alt text. The page must not
/// have any problems.
pub fn render_page(source: &str, title: &str, image: impl Fn(&str, &str) -> String) -> String {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let is_main = |event| {
        matches!(
            event,
            Event::Start(Tag::Heading {
                level: HeadingLevel::H1,
                ..
            })
        )
    };
    let html = to_html(source, |level| level, image);
    if Parser::new(source).any(is_main) {
        html
    } else {
        let mut heading = String::new();
        pulldown_cmark::html::push_html(
            &mut heading,
            [
                Event::Start(Tag::Heading {
                    level: HeadingLevel::H1,
                    id: None,
                    classes: Vec::new(),
                    attrs: Vec::new(),
                }),
                Event::Text(title.into()),
                Event::End(pulldown_cmark::TagEnd::Heading(HeadingLevel::H1)),
            ]
            .into_iter(),
        );
        heading + &html
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_a_heading_only_if_there_is_none() {
        let render = |source| render_page(source, "Q & A", |path, alt| format!("[{path}|{alt}]"));
        assert_eq!(render("Hi"), "<h1>Q &amp; A</h1>\n<p>Hi</p>\n");
        assert_eq!(
            render("# Us\n\n## Team\n\n![Me](me.jpg)"),
            "<h1>Us</h1>\n<h2>Team</h2>\n<p>[me.jpg|Me]</p>\n"
        );
    }

    #[test]
    fn finds_problems() {
        for (source, line, message, help) in [
            ("\n \n", 1, "This page is empty", "Write its text here"),
            (
                "\n+++\nname = \"About\"\n+++\nHi",
                2,
                "Pages don't have settings",
                "Remove both +++ lines and everything between them",
            ),
            (
                "# Us\n\n![Me](you.jpg)",
                3,
                "There is no image called \"you.jpg\" in the pages folder",
                "Upload it to the pages folder, or remove it from a page",
            ),
            (
                "Hi\n<br>",
                2,
                "HTML is not allowed in a page",
                "Use Markdown instead, for example **bold** or [link](https://example.com)",
            ),
        ] {
            let found = check_page(source, &["me.jpg".to_owned()]);
            assert_eq!(found, [Problem::new(line, message, help)]);
        }
        assert_eq!(
            check_page("\u{feff}![Me](me.jpg)", &["me.jpg".to_owned()]),
            []
        );
    }
}
