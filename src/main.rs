use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

struct TriggerContent {
    context: Option<String>, // The context or nuance (if any) behind the instance
    interval: Range<u64>,    // The time within the film/episode where this happens
}

/// Recursively walk `nodes` and return the first Text node found.
fn find_text<'a>(nodes: &'a [Node]) -> Option<&'a Text> {
    for node in nodes {
        // 1) If this node *is* a Text, return it
        if let Node::Text(text) = node {
            return Some(text);
        }
        // 2) Otherwise recurse into its children (if any)
        if let Some(children) = node.children() {
            if let Some(txt) = find_text(children) {
                return Some(txt);
            }
        }
    }
    None
}

use markdown::{
    ParseOptions,
    mdast::{Node, Text},
    to_mdast,
};
use subparse::{get_subtitle_format, parse_str};

/// This function reads the content of a file to a `String`.
fn read_file(path: &Path) -> String {
    let mut file = File::open(path).expect("failed to open file");
    let mut s = String::new();
    file.read_to_string(&mut s).expect("failed to read file");
    s
}

#[derive(Debug)]
struct Interest {
    line: String,
    start_time: i64,
}

fn main() {
    // Paths to your files
    let subs_path = PathBuf::from(
        "/home/miles/Downloads/SUBDL.com__bee.movie1160627/Bee.Movie.2007.1080p.BluRay.H264.AAC-RARBG.srt",
    );
    let questions_path = PathBuf::from("../questions.md");

    let question_content = read_file(&questions_path);
    let mdast =
        to_mdast(&question_content, &ParseOptions::default()).expect("markdown parsing failed");

    let mut sections = Vec::new();

    let mut questions = Vec::new();

    if let Some(root_children) = mdast.children() {
        for node in root_children {
            println!("{:?}", node);
            match node {
                markdown::mdast::Node::Heading(h) => {
                    sections.push(find_text(&h.children).unwrap().value.clone());
                }
                markdown::mdast::Node::List(list) => {
                    for item in list.children.clone() {
                        questions.push(find_text(&item.children().unwrap()).unwrap().value.clone());
                    }
                }
                _ => {}
            }
        }
    }

    let file_content = read_file(&subs_path);
    let trigger_word = "bee";

    let fmt = get_subtitle_format(subs_path.extension(), file_content.as_bytes())
        .expect("unknown subtitle format");
    let mut subtitle_file = parse_str(fmt, &file_content, 25.0).expect("subtitle parser error");

    let entries = subtitle_file
        .get_subtitle_entries()
        .expect("unexpected error getting entries");
    for entry in entries {
        if let Some(line) = entry.line {
            if line.contains(trigger_word) {
                let interest = Interest {
                    line,
                    start_time: entry.timespan.start.secs(),
                };
                println!("Triggered: {:?}", interest);
            }
        }
    }

    let out_bytes = subtitle_file.to_data().expect("failed to serialize");
    println!("{:#?}{:#?}", questions, sections);
}
