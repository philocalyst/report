use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

use markdown::{ParseOptions, to_mdast};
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

    if let Some(root_children) = mdast.children() {
        for node in root_children {
            match node {
                markdown::mdast::Node::Heading(h) => {
                    println!("Found heading: {:?}", h);
                }
                markdown::mdast::Node::List(list) => {
                    for item in &list.children {
                        // Each child here is a ListItem
                        if let markdown::mdast::Node::ListItem(li) = item {
                            for block in &li.children {
                                if let markdown::mdast::Node::Paragraph(p) = block {
                                    for inline in &p.children {
                                        if let markdown::mdast::Node::Strong(s) = inline {
                                            println!("  bold text: {:#?}", s);
                                        }
                                    }
                                }
                            }
                        }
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
    let out_str = String::from_utf8(out_bytes).expect("utf-8 conversion error");
    // println!("{}", out_str);
}
