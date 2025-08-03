use std::path::Path;
use std::path::PathBuf;
use subparse::{get_subtitle_format, parse_str};

use std::fs;

use markdown::{ParseOptions, to_mdast};

/// This function reads the content of a file to a `String`.
fn read_file(path: &Path) -> String {
    use std::io::Read;
    let mut file = std::fs::File::open(path).unwrap();
    let mut s = String::new();
    file.read_to_string(&mut s).unwrap();
    s
}

#[derive(Debug)]
struct Interest {
    line: String,
    start_time: i64,
}

fn main() {
    // your setup goes here
    let path = PathBuf::from(
        "/home/miles/Downloads/SUBDL.com__bee.movie1160627/Bee.Movie.2007.1080p.BluRay.H264.AAC-RARBG.srt",
    );

    let questions_path = PathBuf::from("../questions.md");

    let question_content = read_file(&questions_path);

    let questions = to_mdast(&question_content, &ParseOptions::default()).unwrap();

    let focus = questions.children().unwrap();

    for node in focus {
        match node {
            markdown::mdast::Node::Heading(heading) => {
                println!("{:?}", heading);
            }
            markdown::mdast::Node::List(list_head) => {
                for child in list_head.children.clone() {
                    println!("{:#?}", child);
                    match child {
                        markdown::mdast::Node::Paragraph(pargraph) {
                        for children in child.children().clone() {
                        
                        match children {
                    
                        markdown::mdast::Node::Strong(strong) => {
                            println!("{:#?}", strong);
                        }
                        _ => {}
                        }
                        }
                    _ => {}
                    }
                    }
                }
            }
            _ => {}
        }
    }

    let file_content: String = read_file(&path); // your own load routine

    let trigger_word = "bee";

    // parse the file
    let format =
        get_subtitle_format(path.extension(), file_content.as_bytes()).expect("unknown format");
    let mut subtitle_file = parse_str(format, &file_content, 25.0).expect("parser error");
    let mut subtitle_entries = subtitle_file
        .get_subtitle_entries()
        .expect("unexpected error");

    for entry in subtitle_entries {
        if let Some(line) = entry.line {
            if line.contains(trigger_word) {
                let test = Interest {
                    line,
                    start_time: entry.timespan.start.secs(),
                };
                // println!("{:?}", test);
            }
        }
    }

    // print the corrected file to stdout
    let data: Vec<u8> = subtitle_file.to_data().expect("unexpected errror");
    let data_string = String::from_utf8(data).expect("UTF-8 conversion error");
}
