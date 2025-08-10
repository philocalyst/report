use gemini_rs::{
    self, Chat, Client,
    chat::Text,
    types::{GenerationConfig, Response, Schema, Type},
};
use pdfium_render::prelude::*;
use regex::Regex;
use serde_json::json;

struct TriggerSource {
    questions: Vec<String>,
    sections: Vec<String>,
    global_prompt: String,
}

use std::{
    collections::BTreeMap,
    error::Error,
    ffi::OsStr,
    fs::{self, File},
    io::Read,
    ops::Range,
    path::{Path, PathBuf},
};

enum ContentWarning {
    SomeoneLeavesWithoutGoodbye(TriggerContent),
    AnimalAbandoned(TriggerContent),
    ChildAbandonedByParent(TriggerContent),
    AbusedPersonForgivesAbuser(TriggerContent),
    SomeoneGaslighted(TriggerContent),
    AbusedBecomesAbuser(TriggerContent),
    SomeoneStalked(TriggerContent),
    ChildAbused(TriggerContent),
    DomesticViolence(TriggerContent),
    WomanBrutalizedForSpectacle(TriggerContent),
    SomeoneAbusedWithBelt(TriggerContent),
    AbusiveParents(TriggerContent),
    Addiction(TriggerContent),
    AlcoholAbuse(TriggerContent),
    DrugUse(TriggerContent),
    AnimalsHarmedInMaking(TriggerContent),
    HorseDies(TriggerContent),
    AnimalDies(TriggerContent),
    AnimalsAbused(TriggerContent),
    DogFighting(TriggerContent),
    DeadAnimal(TriggerContent),
    AnimalSad(TriggerContent),
    RabbitsHarmed(TriggerContent),
    CatDies(TriggerContent),
    PetDies(TriggerContent),
    DragonDies(TriggerContent),
    SpidersPresent(TriggerContent),
    AlligatorsOrCrocodilesPresent(TriggerContent),
    SnakesPresent(TriggerContent),
    SharksPresent(TriggerContent),
    BugsPresent(TriggerContent),
    SomeoneRestrained(TriggerContent),
    OnscreenRape(TriggerContent),
    SexualAssault(TriggerContent),
    HeldUnderWater(TriggerContent),
    WomanSlapped(TriggerContent),
    Pedophilia(TriggerContent),
    SomeoneDrugged(TriggerContent),
    JokesAboutSexualAssaultOnMen(TriggerContent),
    BeatenByBully(TriggerContent),
    MouthCovered(TriggerContent),
    RapeMentioned(TriggerContent),
    CrushedToDeath(TriggerContent),
    GenitalTraumaMutilation(TriggerContent),
    HeadSquashed(TriggerContent),
    BurnedAlive(TriggerContent),
    FingerToeMutilation(TriggerContent),
    BuriedAlive(TriggerContent),
    Stabbed(TriggerContent),
    Choked(TriggerContent),
    Cannibalism(TriggerContent),
    BodyHorror(TriggerContent),
    EyeMutilation(TriggerContent),
    Dislocations(TriggerContent),
    ExcessiveGore(TriggerContent),
    ThroatMutilation(TriggerContent),
    HandsDamaged(TriggerContent),
    Asphyxiation(TriggerContent),
    BreathingStruggle(TriggerContent),
    Unconsciousness(TriggerContent),
    BrokenBone(TriggerContent),
    Torture(TriggerContent),
    Decapitation(TriggerContent),
    Amputation(TriggerContent),
    TeethDamaged(TriggerContent),
    FallDownStairs(TriggerContent),
    FallToDeath(TriggerContent),
    AchillesTendonInjury(TriggerContent),
    ShavingCutting(TriggerContent),
    Seizure(TriggerContent),
    Hanging(TriggerContent),
    MinorSexualized(TriggerContent),
    InfantAbducted(TriggerContent),
    KidDies(TriggerContent),
    BedbugsPresent(TriggerContent),
    SelfSacrifice(TriggerContent),
    MajorCharacterDies(TriggerContent),
    SomeoneDies(TriggerContent),
    NonHumanCharacterDies(TriggerContent),
    DisabledActorAbleBodied(TriggerContent),
    Overdose(TriggerContent),
    ParentDies(TriggerContent),
    Cheating(TriggerContent),
    ChildToyDestroyed(TriggerContent),
    FamilyMemberDies(TriggerContent),
    Kidnapping(TriggerContent),
    TrypophobicContent(TriggerContent),
    MannequinsPresent(TriggerContent),
    NaturalBodiesOfWater(TriggerContent),
    RazorsPresent(TriggerContent),
    ClownsPresent(TriggerContent),
    Possession(TriggerContent),
    ShowerScene(TriggerContent),
    GhostsPresent(TriggerContent),
    JumpScares(TriggerContent),
    Incontinence(TriggerContent),
    Farting(TriggerContent),
    SomeoneEaten(TriggerContent),
    Vomiting(TriggerContent),
    OnscreenPooping(TriggerContent),
    Spitting(TriggerContent),
    NineElevenDepictions(TriggerContent),
    Copaganda(TriggerContent),
    Incarceration(TriggerContent),
    BisexualCheating(TriggerContent),
    TransPredatoryDepiction(TriggerContent),
    TransphobicSlurs(TriggerContent),
    Deadnaming(TriggerContent),
    LGBTOuting(TriggerContent),
    Misgendering(TriggerContent),
    HomophobicSlurs(TriggerContent),
    LGBTPersonDies(TriggerContent),
    HateSpeech(TriggerContent),
    Blackface(TriggerContent),
    LargeAgeGap(TriggerContent),
    DemonsHellPresent(TriggerContent),
    ReligionDiscussed(TriggerContent),
    SexualContent(TriggerContent),
    VirginityLoss(TriggerContent),
    BDSM(TriggerContent),
    IncestuousRelationships(TriggerContent),
    NudeScenes(TriggerContent),
    SexualObjectification(TriggerContent),
    Bestiality(TriggerContent),
    MaleRidiculedForCrying(TriggerContent),
    Stroke(TriggerContent),
    ChronicIllness(TriggerContent),
    DementiaAlzheimers(TriggerContent),
    TerminalIllness(TriggerContent),
    AntiAbortionThemes(TriggerContent),
    ExistentialismDebated(TriggerContent),
    FatSuits(TriggerContent),
    Homelessness(TriggerContent),
    SantaSpoiled(TriggerContent),
    EndCreditScenes(TriggerContent),
    SadEnding(TriggerContent),
    HitByCar(TriggerContent),
    CarCrash(TriggerContent),
    CarHonkTireScreech(TriggerContent),
    PlaneCrash(TriggerContent),
    NuclearExplosion(TriggerContent),
    Drowning(TriggerContent),
    BloodGore(TriggerContent),
    GunViolence(TriggerContent),
}

enum Answer {
    Yes,
    No,
}

struct TriggerContent {
    context: Option<String>, // The context or nuance (if any) behind the instance
    answer: (Answer, f32),   // Yes or No + associated certainity
}

#[derive(Debug)]
struct WordContext {
    context: Option<String>, // The context behind the usage
    interval: Range<u64>,    // The time within the film/episode where this happens (in seconds)
    speakers: Vec<String>,   // The person/character who vocalized the word
}

use subparse::{get_subtitle_format, parse_str};

/// Code to get all of the files in a directory as a pathbuf
fn list_files(dir: &Path) -> Result<Vec<PathBuf>, eyre::Error> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        // We don't want to try and extract something from a non-pdf file
        if path.is_file() && path.extension().unwrap_or(OsStr::new("")) == OsStr::new("pdf") {
            files.push(path);
        }
    }
    Ok(files)
}

/// Searches for lines containing the trigger word in subtitle entries.
fn subtitle_hits(file_path: &Path, trigger_word: &str) -> Result<Vec<WordContext>, eyre::Error> {
    let file_content = fs::read(file_path)?;
    let format = get_subtitle_format(file_path.extension(), &file_content).unwrap();
    let mut subtitle_file = parse_str(format, str::from_utf8(&file_content)?, 25.0).unwrap();

    let entries = subtitle_file.get_subtitle_entries().unwrap();
    let mut matches = Vec::new();

    for entry in entries {
        if let Some(line) = entry.line {
            if line.contains(trigger_word) {
                let word_context = WordContext {
                    context: Some(line),
                    interval: entry.timespan.start.secs() as u64..entry.timespan.end.secs() as u64,
                    speakers: Vec::new(),
                };
                matches.push(word_context);
            }
        }
    }

    Ok(matches)
}

/// Take the questions.md file that is responsible for defining all of the questions
fn parse_questions(content: &str) -> Result<TriggerSource, eyre::Error> {
    let list_regex = Regex::new(r"\*\*(?P<inner>.*?)\*\*")?;

    let mut headers = Vec::new();
    let mut questions = Vec::new();
    let mut prompt: String = "".to_string();

    for line in content.lines() {
        if line.contains("##") {
            // Remove header syntax
            headers.push(line.replace("## ", ""));
        } else if line.contains("**") {
            if let Some(caps) = list_regex.captures(line) {
                questions.push(caps["inner"].to_string());
            }
        }
        if line.contains(">") {
            prompt = line.replace(">", "");
        }
    }

    let result = TriggerSource {
        questions,
        sections: headers,
        global_prompt: prompt,
    };

    Ok(result)
}

/// Build the schema to run against gemini
fn build_schema(questions: Vec<String>) -> Schema {
    // Build the object properties
    let mut properties = BTreeMap::new();

    // trigger property
    properties.insert(
        "trigger".to_string(),
        Schema {
            schema_type: Some(Type::String),
            enum_values: Some(questions),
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

async fn query_for_triggers(
    client: &mut Chat<Text>,
    prompt: &str,
) -> Result<Response, eyre::Error> {
    Ok(client.send_message(prompt).await?)
}

struct Script {
    report: gemini_rs::types::Part,
    associated_subtitle: PathBuf,
}

const SCRIPT_DIRECTORY: &str = "/home/miles/yep/downloads";

const LIMIT: u32 = 0;

async fn run(source: TriggerSource, client: &mut Chat<Text>) -> Result<Vec<Script>, eyre::Error> {
    let available_scripts = list_files(Path::new(SCRIPT_DIRECTORY))?;

    let mut count = 0;
    for script in available_scripts {
        let document_text = extract_text(script)?;
        let prompt: String = format!(
        "Analyze this script for content warnings. For each ContentWarning type, determine if it
occurs and provide context, regardless if the answer is No or not:\n\n{}\n\nReturn a JSON
array with entries for each relevant warning found.{}",
        document_text, source.global_prompt
    );

        if count > LIMIT {
            break;
        }
        count += 1;

        let response = query_for_triggers(client, &prompt).await?;

        let model_feedback = response.candidates[0].content.parts[0];

        Script {
            report: model_feedback,
            associated_subtitle: todo!(),
        }
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), eyre::Error> {
    let api_key = std::env::var("GEMINI_API_KEY").expect("Set GEMINI_API_KEY environment variable");

    let mut client = Client::new(api_key);

    let markdown = include_str!("../questions.md");

    let source = parse_questions(markdown)?;

    let response_schema = build_schema(source.questions.clone());

    configure_client(client, response_schema);

    // // Configuration
    // let subtitle_path = PathBuf::from(
    //     "/home/miles/Downloads/SUBDL.com__bee.movie1160627/Bee.Movie.2007.1080p.BluRay.H264.AAC-RARBG.srt",
    // );
    // let questions_path = PathBuf::from("../questions.md");
    // let trigger_word = "bee";

    // // Process files
    // process_files(&subtitle_path, &questions_path, trigger_word)?;

    Ok(())
}
