use gemini_rs::{
    self, Chat, Client,
    chat::Text,
    types::{Schema, Type},
};

use heck::{ToTitleCase, ToUpperCamelCase};

use pdfium_render::prelude::*;
use regex::Regex;
use tracing::{Level, info};
use tracing_subscriber::{
    EnvFilter, // Provides the `init` method for convenience
    fmt,
    prelude::*,
};

mod questions;

use TheMovieDB::{Genres, Search};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
struct MovieDBResponse {
    page: u32,
    results: Vec<Show>,
    total_pages: u32,
    total_results: u32,
}

#[derive(Debug, Clone, Deserialize)]
struct Show {
    adult: bool,
    #[serde(default)]
    backdrop_path: Option<String>,
    #[serde(default)]
    first_air_date: Option<String>,
    genre_ids: Option<Vec<u32>>,
    id: u32,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    origin_country: Option<Vec<String>>,
    #[serde(default)]
    original_language: Option<String>,
    #[serde(default)]
    original_name: Option<String>,
    #[serde(default)]
    overview: Option<String>,
    popularity: f64,
    #[serde(default)]
    poster_path: Option<String>,
    vote_average: f64,
    vote_count: u32,
}

#[derive(Serialize, Deserialize)]
struct SchemaReponse {
    trigger: String,
    context: Option<String>,
    answer: String,
    certainty: f32,
}

use std::{
    collections::{BTreeMap, HashMap},
    env::current_dir,
    error::Error,
    ffi::OsStr,
    fs::{self, File, copy},
    io::Write,
    path::{Path, PathBuf},
    pin::Pin,
    str::FromStr,
    time::Duration,
};

/// Code to get all of the files in a directory as a pathbuf
fn list_files(dir: &Path) -> Result<Vec<PathBuf>, eyre::Error> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        // We don't want to try and extract something from a non-pdf file
        if path.is_file() && path.extension().unwrap_or(OsStr::new("")) == OsStr::new("pdf") {
            files.push(path);
        }
    }
    Ok(files)
}

fn list_files_pure(dir: &Path) -> Result<Vec<PathBuf>, eyre::Error> {
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path: PathBuf = entry.path();
        // We don't want to try and extract something from a non-pdf file
        if path.is_file() && path.extension().unwrap_or(OsStr::new("")) == OsStr::new("toml") {
            files.push(path);
        }
    }
    Ok(files)
}

/// Build the schema to run against gemini
fn build_schema() -> Schema {
    // Build the object properties
    let mut properties = BTreeMap::new();

    // trigger property
    properties.insert(
        "trigger".to_string(),
        Schema {
            schema_type: Some(Type::String),
            enum_values: Some(questions::to_string_array()),
            description: Some("The type of content warning".to_string()),
            ..Default::default()
        },
    );

    // context property
    properties.insert(
        "context".to_string(),
        Schema {
            schema_type: Some(Type::String),
            description: Some("Context or nuance behind the trigger instance".to_string()),
            nullable: Some(true),
            ..Default::default()
        },
    );

    // answer property
    properties.insert(
        "answer".to_string(),
        Schema {
            schema_type: Some(Type::String),
            enum_values: Some(vec!["Yes".to_string(), "No".to_string()]),
            description: Some("Whether the trigger occurs".to_string()),
            ..Default::default()
        },
    );

    // certainty property
    properties.insert(
        "certainty".to_string(),
        Schema {
            schema_type: Some(Type::Number),
            description: Some("Confidence level between 0.0 and 1.0".to_string()),
            ..Default::default()
        },
    );

    // Build the object schema
    let object_schema = Schema {
        schema_type: Some(Type::Object),
        properties: Some(properties),
        required: Some(vec![
            "trigger".to_string(),
            "answer".to_string(),
            "certainty".to_string(),
        ]),
        property_ordering: Some(vec![
            "trigger".to_string(),
            "context".to_string(),
            "answer".to_string(),
            "certainty".to_string(),
        ]),
        ..Default::default()
    };

    // Build the array schema
    Schema {
        schema_type: Some(Type::Array),
        items: Some(Box::new(object_schema)),
        description: Some("Array of content warning analyses".to_string()),
        ..Default::default()
    }
}

fn extract_text(pdf: PathBuf) -> Result<String, eyre::Error> {
    let pdfium: Pdfium = Pdfium::default();

    let mut document_text: String = String::new();

    // Load document
    let doc: PdfDocument<'_> = pdfium.load_pdf_from_file(&pdf, None)?;
    for (_, page) in doc.pages().iter().enumerate() {
        document_text.push_str(&page.text()?.all());
    }
    Ok(document_text)
}

fn configure_client(client: Client, schema: Schema) -> Chat<Text> {
    let mut chat = client.chat("gemini-2.5-flash");
    chat.config_mut().temperature = Some(0.0);
    chat.config_mut().response_mime_type = Some(String::from("application/json"));
    chat.config_mut().response_schema = Some(schema);
    chat
}

use eyre::{Context, Result, eyre};
use futures::{Stream, StreamExt, stream};
use opensubs::{Filters, Language, OrderBy, Response, SearchBy};
use tokio::{io::AsyncWriteExt, time::timeout};

use crate::questions::{PROMPT, Trigger};

#[derive(Serialize, PartialEq, Debug, Deserialize)]
enum MediaType {
    Movie,
    Show(u32), // 3- or 4-digit episode code (e.g., 101 -> S01E01, 1001 -> S10E01)
}

#[derive(Serialize, Deserialize)]
pub struct Script {
    report: Vec<SchemaReponse>,
    summary: String,
    genres: Vec<u32>,
    season_episode: Option<(u32, u32)>,
    year: Option<u32>,
    name: String,
    kind: MediaType,
}

const SCRIPT_DIRECTORY: &str = "/home/miles/yep/downloads";

// Keep original semantics: LIMIT = 0 -> process 1 file; else process LIMIT + 1 files
const LIMIT: u32 = 100;

// External types/functions assumed to exist in your codebase
// query_for_triggers(client, &prompt) -> eyre::Result<ResponseLike>
// list_files(Path) -> eyre::Result<Vec<PathBuf>>
// extract_text(path: PathBuf) -> eyre::Result<String>

pub async fn run() -> Result<Pin<Box<dyn Stream<Item = Prepared> + Send>>> {
    // Stage 0: enumerate files
    let mut available_scripts = list_files(Path::new(SCRIPT_DIRECTORY))?;
    if available_scripts.is_empty() {
        return Ok(Box::pin(stream::empty()));
    }

    // Match original LIMIT semantics
    let to_process = if LIMIT == 0 {
        1usize
    } else {
        (LIMIT + 1) as usize
    };
    available_scripts.truncate(to_process);

    // Stage 1: prepare everything heavy (filename parsing, text extraction, subtitle fetch)
    // in parallel. We pipeline compute and network here. Gemini calls come later.
    let prepared_stream = stream::iter(available_scripts.into_iter())
        .map(|script_path| async move { prepare_item(script_path).await })
        .buffer_unordered(num_cpus::get())
        .filter_map(|res| async move {
            match res {
                Ok(v) => Some(v),
                Err(e) => {
                    tracing::warn!("prepare_item failed: {e:?}");
                    None
                }
            }
        });

    info!("Collected all of the script information, beginning to query gemini");

    // This is where it gets tricky - we need access to the client in the stream
    // We'll return a stream that the caller needs to process
    Ok(Box::pin(prepared_stream))
}

fn should_process(path: &PathBuf, item: &Prepared) -> eyre::Result<bool> {
    if path.exists() {
        if let Some((_, season_episode)) = item.season_episode {
            // This is a show
            let files = list_files_pure(path)?;
            println!("{}", season_episode.to_string());
            let already_exists = files.iter().any(|file_path| {
                file_path
                    .components()
                    .last()
                    .unwrap()
                    .as_os_str()
                    .to_str()
                    .unwrap()
                    .contains(&season_episode.to_string())
            });

            if already_exists {
                return Ok(false);
            }
        } else {
            let paths = list_files_pure(path)?;

            // This would be the subtitle, so continue
            if paths.len() == 1 {
                println!("{path:?}");
                return Ok(true);
            }
            // This is a movie
            return Ok(false);
        }
    }

    Ok(true)
}

pub async fn process_prepared_item(client: &mut Chat<Text>, item: Prepared) -> Result<Script> {
    let mut path = get_script_dir(&item.name, item.year, item.season_episode);
    let prompt = format!(
        "Analyze this script for each of these content warnings{:?}. For each ContentWarning \
         type, determine if it occurs and provide context, regardless if \
         the answer is No or not:\n\n{}\n\nReturn a JSON array with entries \
         for each relevant warning found.{}",
        questions::get_all_questions(),
        item.document_text,
        PROMPT
    );

    if !should_process(&path, &item)? {
        return Err(eyre!("item already exists"));
    }

    info!("Querying gemini for {}", item.name);
    let response = client.send_message(&prompt).await?;

    info!("Processing the models response");
    let model_feedback = response
        .candidates
        .get(0)
        .map(|c| c.content.parts.clone())
        .unwrap()
        .iter()
        .map(|part| part.text.clone().unwrap_or("".to_string()))
        .collect::<Vec<String>>()
        .join("");

    println!("{model_feedback}");
    let mut response: Vec<SchemaReponse> = serde_json::from_str(&model_feedback)?;

    response.iter_mut().for_each(|schema| {
        let trigger = &schema.trigger;

        let enum_trigger = match Trigger::from_str(trigger) {
            Ok(num) => num,
            Err(err) => {
                println!("{trigger}");
                return err;
            }
        };

        schema.trigger = String::from(enum_trigger.to_question().content);
    });

    let search = Search::new();
    let mut options = HashMap::new();
    options.insert("query".to_string(), item.name.clone());

    info!("Querying the TMDB");
    let results = match item.kind {
        MediaType::Movie => {
            let search_results = search.movie(Some(options)).await.unwrap();
            dbg!(&search_results);
            let results: MovieDBResponse = serde_json::from_value(search_results)?;
            results
        }
        MediaType::Show(_) => {
            let search_results = search.tv(Some(options)).await.unwrap();
            dbg!(&search_results);
            let results: MovieDBResponse = serde_json::from_value(search_results)?;
            results
        }
    };

    let first = results.results[0].clone();

    if let Some(poster_path) = first.poster_path.clone() {
        match item.kind {
            MediaType::Movie => {}
            MediaType::Show(_) => path = path.parent().unwrap().to_path_buf(),
        }

        path = path.join("poster.png");

        download_poster(&poster_path, "original", &path).await?;
    }

    std::thread::sleep(Duration::from_secs(30));

    Ok(Script {
        report: response,
        summary: first.overview.clone().unwrap_or_default(),
        name: item.name,
        genres: first.clone().genre_ids.unwrap_or_default(),
        kind: item.kind,
        season_episode: item.season_episode,
        year: item.year,
    })
}

async fn download_poster(
    poster_path: &str,
    size: &str,
    output_path: &Path,
) -> Result<(), eyre::Error> {
    // Build the full URL
    let base_url = "https://image.tmdb.org/t/p";
    let url = format!(
        "{}/{}/{}",
        base_url,
        size,
        poster_path.trim_start_matches('/')
    );

    info!("Downloading from: {}", url);

    // Create HTTP client
    let client = reqwest::Client::new();

    // Send GET request
    let response = client.get(&url).send().await?;

    // Ensure success
    if !response.status().is_success() {
        return Err(eyre!("Failed to download: {}", response.status()).into());
    }

    // Make sure the whole path is there first
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent).ok();
    }

    // Create file to save image
    let mut file = File::create(output_path)?;

    // Stream bytes into file
    let content = response.bytes().await?;
    file.write(&content)?;

    info!("Saved poster to {:?}", output_path);
    Ok(())
}

pub struct Prepared {
    name: String,
    kind: MediaType,
    season_episode: Option<(u32, u32)>,
    year: Option<u32>,
    document_text: String,
    subtitle_path: PathBuf,
}

async fn prepare_item(script_path: PathBuf) -> Result<Prepared> {
    let ParsedMedia {
        title,
        year,
        kind,
        season_episode,
    } = parse_media_from_path(&script_path)?;

    info!("Starting the text extraction process for {title}");
    // 1) Extract document text; likely CPU-bound, use spawn_blocking.
    let extracted = {
        let script_path_cloned = script_path.clone();
        tokio::task::spawn_blocking(move || extract_text(script_path_cloned))
            .await
            .wrap_err("join error in extract_text")??
    };

    let subtitle_file = build_subtitle_output_path(&title, &kind, season_episode, year);
    if !subtitle_file.exists() {
        // Build a query text suitable for OpenSubtitles search
        let query_text = build_opensubs_query(&title, &kind, season_episode, year);

        if let Err(err) = find_and_download_best_subtitle(&query_text, year, &subtitle_file).await {
            tracing::warn!(
                "subtitle search/download failed for '{}': {err:?}",
                query_text
            );
            // It's okay if we couldn't download; we still return a path where
            // a caller could expect it to be if later re-run.
        }
    }

    Ok(Prepared {
        name: title,
        kind,
        season_episode,
        year,
        document_text: extracted,
        subtitle_path: subtitle_file,
    })
}

// Filename parsing
// Examples:
//   - ".../euphoria-101-pilot-2019.pdf" -> Show(101), title="euphoria", year=Some(2019)
//   - ".../8-mile-2002.pdf" -> Movie, title="8 mile", year=Some(2002)
//   - ".../altered-carbon-101-out-of-the-past-2018.pdf" -> Show(101)
//   - ".../2001-a-space-odyssey-.pdf" -> Movie, title="2001 a space odyssey", year=None
//   - ".../1899-101-the-ship-2022.pdf" -> Show(101), title="1899", year=Some(2022)
// -------------------------------------------------------------------------------------------------

struct ParsedMedia {
    title: String,
    year: Option<u32>,
    kind: MediaType,
    season_episode: Option<(u32, u32)>, // (season, episode) if Show
}

fn parse_media_from_path(path: &Path) -> Result<ParsedMedia> {
    let raw_stem = path
        .file_stem()
        .and_then(OsStr::to_str)
        .ok_or_else(|| eyre!("invalid file name {:?}", path))?;

    // Tokenize by hyphen, drop empties
    let mut tokens: Vec<String> = raw_stem
        .split('-')
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().to_string())
        .collect();

    // Possible year at the end
    let year = if let Some(last) = tokens.clone().last() {
        if is_year_token(last) {
            tokens.pop();
            last.parse::<u32>().ok()
        } else {
            None
        }
    } else {
        None
    };

    // Detect episode code: a 3- or 4-digit token (e.g., 101, 1001) with at least one
    // non-numeric token after it (excluding the year we already popped).
    let episode_idx = tokens.iter().position(|tok| {
        is_episode_code(tok)
            && tokens
                .iter()
                .skip_while(|t| *t != tok)
                .skip(1)
                .any(|rest| !rest.chars().all(|c| c.is_ascii_digit()))
    });

    let (title_tokens, kind, season_episode) = if let Some(idx) = episode_idx {
        let code = tokens[idx].parse::<u32>().unwrap_or(0);
        let (season, episode) = split_episode_code(code);
        let title_tokens = tokens[..idx].to_vec();
        (title_tokens, MediaType::Show(code), Some((season, episode)))
    } else {
        (tokens.clone(), MediaType::Movie, None)
    };

    let title = title_tokens.join(" ").replace("  ", " ").to_lowercase();

    Ok(ParsedMedia {
        title,
        year,
        kind,
        season_episode,
    })
}

fn is_year_token(s: &str) -> bool {
    let is_digits = s.len() == 4 && s.chars().all(|c| c.is_ascii_digit());
    if !is_digits {
        return false;
    }
    // Guard typical movie-year ranges; flexible but avoids false positives
    if let Ok(y) = s.parse::<u32>() {
        (1900..=2100).contains(&y)
    } else {
        false
    }
}

fn is_episode_code(s: &str) -> bool {
    (s.len() == 3 || s.len() == 4) && s.chars().all(|c| c.is_ascii_digit())
}

fn split_episode_code(code: u32) -> (u32, u32) {
    // e.g., 101 -> (1, 1); 121 -> (1, 21); 1001 -> (10, 1)
    let season = code / 100;
    let episode = code % 100;
    (season, episode)
}

fn build_display_name(
    title: &str,
    kind: &MediaType,
    season_episode: Option<(u32, u32)>,
    year: Option<u32>,
) -> String {
    let pretty_title = title.to_title_case();
    let suffix = match (kind, season_episode, year) {
        (MediaType::Movie, _, Some(y)) => format!(" ({y})"),
        (MediaType::Movie, _, None) => String::new(),
        (MediaType::Show(_), Some((s, e)), Some(y)) => {
            format!(" S{:02}E{:02} ({y})", s, e)
        }
        (MediaType::Show(_), Some((s, e)), None) => format!(" S{:02}E{:02}", s, e),
        _ => String::new(),
    };
    format!("{pretty_title}{suffix}")
}

// -------------------------------------------------------------------------------------
// OpenSubtitles: search and download best English subtitle by downloads
// -------------------------------------------------------------------------------------

fn build_opensubs_query(
    title: &str,
    kind: &MediaType,
    season_episode: Option<(u32, u32)>,
    year: Option<u32>,
) -> String {
    match (kind, season_episode, year) {
        (MediaType::Show(_), Some((s, e)), _) => {
            format!("{title} s{:02}e{:02}", s, e)
        }
        (MediaType::Movie, _, Some(y)) => format!("{title} {y}"),
        _ => title.to_string(),
    }
}

fn build_subtitle_output_path(
    title: &str,
    kind: &MediaType,
    season_episode: Option<(u32, u32)>,
    year: Option<u32>,
) -> PathBuf {
    let mut stem = "main".to_string();

    let path = get_script_dir(title, year, season_episode);

    if let Some((_, episode)) = season_episode {
        stem = format!("episode-{}", episode);
    }

    // Store final output as .srt when we can extract; if file is zipped and cannot be
    // extracted, we fallback to .zip.
    let output = Path::new(&path).join(format!("{stem}.srt"));

    info!("Saving subtitle at {output:?}");
    output
}

async fn find_and_download_best_subtitle(
    query_text: &str,
    year: Option<u32>,
    dest_srt: &Path,
) -> Result<()> {
    // Configure filters: English, order by Downloads, include year for movies
    let mut filters = Filters::default()
        .languages(&[Language::English])
        .order_by(OrderBy::Downloads);

    if let Some(y) = year {
        filters = filters.year(y);
    }

    info!("Searching for subtitiles with the query: {}", query_text);

    let filters = filters.build();

    // First search pass

    let resp = opensubs::search(SearchBy::MovieAndFilter(query_text, filters))
        .await
        .map_err(|_| eyre!("subtitle search timed out"))?;

    // Resolve to a list of subtitles
    let subs = match resp {
        Response::Movie(movies) => {
            // Choose the top movie (already ordered by Downloads)
            if let Some(movie) = movies.first() {
                let subs_resp = opensubs::search(SearchBy::Url(&movie.subtitles_link))
                    .await
                    .map_err(|_| eyre!("subtitle detail fetch timed out"))?;
                match subs_resp {
                    Response::Subtitle(_, subs) => subs,
                    _ => Vec::new(),
                }
            } else {
                Vec::new()
            }
        }
        Response::Subtitle(_, subs) => subs,
    };

    if subs.is_empty() {
        return Err(eyre!("no subtitles found for '{query_text}'"));
    }

    // Take the best one (sorted by Downloads via Filter order)
    let best = &subs[0];

    // The crate exposes a "subtitle download link." The field name is `download`.
    // If the crate uses a different field (e.g., download_link), change here.
    let download_url = &best.download_link;

    info!("Downloading subtitle from {download_url} to {dest_srt:?}");

    download_subtitle(download_url, dest_srt)
        .await
        .wrap_err("subtitle download failed")?;

    Ok(())
}

async fn download_subtitle(download_url: &str, dest_srt: &Path) -> Result<()> {
    let client = reqwest::Client::new();
    let res = client.get(download_url).send().await?;
    if !res.status().is_success() {
        return Err(eyre!(
            "download failed with status {}",
            res.status().as_u16()
        ));
    }

    let bytes = res.bytes().await?;
    if looks_like_zip(&bytes) {
        info!("Determined to be a zip file, extracting");
        // Extract first .srt (or .sub) entry to dest_srt; fall back to .zip on failure
        let dest = dest_srt.to_path_buf();
        tokio::task::spawn_blocking(move || extract_zip_first_subtitle(&bytes, &dest))
            .await
            .wrap_err("join failure in zip extraction")??;
    } else {
        // Assume it's plaintext .srt
        if let Some(parent) = dest_srt.parent() {
            tokio::fs::create_dir_all(parent).await.ok();
        }
        let mut f = tokio::fs::File::create(dest_srt).await?;
        f.write_all(&bytes).await?;
        f.flush().await?;
    }

    Ok(())
}

fn looks_like_zip(bytes: &[u8]) -> bool {
    // ZIP magic: PK 0x03 0x04
    bytes.len() > 4 && bytes[0] == 0x50 && bytes[1] == 0x4B && bytes[2] == 0x03 && bytes[3] == 0x04
}

fn extract_zip_first_subtitle(zip_bytes: &[u8], dest_srt: &Path) -> Result<()> {
    use std::io::Read;
    let reader = std::io::Cursor::new(zip_bytes);
    let mut archive = zip::ZipArchive::new(reader).wrap_err("invalid zip")?;

    // Find first .srt or .sub entry
    let mut best_idx: Option<usize> = None;
    for i in 0..archive.len() {
        let file = archive.by_index(i)?;
        let name = file.name().to_lowercase();
        if name.ends_with(".srt") || name.ends_with(".sub") {
            best_idx = Some(i);
            break;
        }
    }

    if let Some(i) = best_idx {
        let mut file = archive.by_index(i)?;
        let mut buf = Vec::with_capacity(file.size() as usize);
        file.read_to_end(&mut buf)?;
        // Use .srt extension by default
        let mut dest = dest_srt.to_path_buf();
        if !dest_as_srt(&dest) {
            dest.set_extension("srt");
        }
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        std::fs::write(dest, buf)?;
        Ok(())
    } else {
        // No .srt/sub inside; save zip next to intended .srt path for manual handling
        let mut zip_path = dest_srt.to_path_buf();
        zip_path.set_extension("zip");
        if let Some(parent) = zip_path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        std::fs::write(zip_path, zip_bytes)?;
        Err(eyre!("zip contained no .srt/.sub files"))
    }
}

fn dest_as_srt(p: &Path) -> bool {
    p.extension()
        .and_then(OsStr::to_str)
        .map(|e| e.eq_ignore_ascii_case("srt"))
        .unwrap_or(false)
}

#[tokio::main]
async fn main() -> Result<(), eyre::Error> {
    let format_layer = fmt::layer()
        .pretty() // Make it pretty with colors and indentation
        .with_thread_ids(true)
        .with_target(true);

    let search = Search::new();

    let my_crate_directive = format!("{}={}", "report", Level::INFO);

    let default_library_directive = "off".to_string(); // 'off' means disable all logs

    let filter_layer = EnvFilter::new(format!(
        "{},{}",
        default_library_directive, my_crate_directive
    ));

    tracing_subscriber::registry()
        .with(filter_layer)
        .with(format_layer)
        .init(); // This sets the subscriber for the entire application

    let api_key = std::env::var("GEMINI_API_KEY").expect("Set GEMINI_API_KEY environment variable");

    let response_schema = build_schema();

    let prepared_stream = run().await?;

    prepared_stream
        .map(|prepared_item| {
            let mut client: Chat<Text> =
                configure_client(Client::new(api_key.clone()), response_schema.clone());
            tokio::spawn(async move { process_prepared_item(&mut client, prepared_item).await })
        })
        .buffer_unordered(num_cpus::get())
        .for_each(|result| async {
            match result {
                Ok(Ok(script)) => {
                    info!("Added models response to the queue");
                    let toml: String = toml::to_string(&script).unwrap();
                    let file_path = name_for_script(&script);
                    write_toml_to_file(&file_path, &toml).await.unwrap();
                }
                Ok(Err(e)) => {
                    tracing::warn!("Failed to process item: {e:?}");
                }
                Err(e) => {
                    tracing::error!("Task join error: {e:?}");
                }
            }
        })
        .await;

    Ok(())
}

async fn write_toml_to_file(
    file_path: &Path,
    toml_content: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    // Ensure the parent directory exists
    if let Some(parent_dir) = file_path.parent() {
        tokio::fs::create_dir_all(parent_dir).await?;
    }

    let mut file = tokio::fs::File::create(file_path).await?;
    file.write_all(toml_content.as_bytes()).await?;

    Ok(())
}

fn get_script_dir(name: &str, year: Option<u32>, season_episode: Option<(u32, u32)>) -> PathBuf {
    let current_dir = current_dir().unwrap();
    let mut path = Path::new(&current_dir)
        .join(name.to_upper_camel_case())
        .join(year.unwrap_or(2025).to_string());

    if let Some((season, _)) = season_episode {
        let season_name: String = format!("Season{}", season);
        path = path.join(season_name);
    }

    path
}

fn name_for_script(script: &Script) -> PathBuf {
    let path = get_script_dir(&script.name, script.year, script.season_episode);

    if let Some((_, episode)) = script.season_episode {
        let episode_name = format!("episode-{}.toml", episode);
        path.join(episode_name)
    } else {
        path.join("info.toml")
    }
}
