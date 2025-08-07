use gemini_rs::{
    self, Chat, Client,
    types::{GenerationConfig, Schema, Type},
};
use pdfium_render::{self, prelude::Pdfium};
use serde_json::json;

use std::{
    collections::BTreeMap,
    fs::File,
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

use markdown::{ParseOptions, mdast::Node, mdast::Text, to_mdast};
use subparse::{get_subtitle_format, parse_str};

/// Recursively walks through markdown nodes and returns the first Text node found.
fn find_text(nodes: &[Node]) -> Option<&Text> {
    for node in nodes {
        // If this node is a Text node, return it
        if let Node::Text(text) = node {
            return Some(text);
        }

        // Otherwise, recurse into its children (if any)
        if let Some(children) = node.children() {
            if let Some(text) = find_text(children) {
                return Some(text);
            }
        }
    }
    None
}

/// Reads the entire content of a file into a String.
fn read_file(path: &Path) -> Result<String, Box<dyn std::error::Error>> {
    let mut file = File::open(path)?;
    let mut content = String::new();
    file.read_to_string(&mut content)?;
    Ok(content)
}

/// Extracts sections (headings) and questions (list items) from markdown content.
fn parse_markdown_content(
    content: &str,
) -> Result<(Vec<String>, Vec<String>), Box<dyn std::error::Error>> {
    let mdast = to_mdast(content, &ParseOptions::default()).unwrap();
    let mut sections = Vec::new();
    let mut questions = Vec::new();

    if let Some(root_children) = mdast.children() {
        for node in root_children {
            println!("{:?}", node);

            match node {
                Node::Heading(heading) => {
                    if let Some(text) = find_text(&heading.children) {
                        sections.push(text.value.clone());
                    }
                }
                Node::List(list) => {
                    for item in &list.children {
                        if let Some(children) = item.children() {
                            if let Some(text) = find_text(children) {
                                questions.push(text.value.clone());
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    Ok((sections, questions))
}

/// Searches for lines containing the trigger word in subtitle entries.
fn find_matching_subtitle_lines(
    file_path: &Path,
    trigger_word: &str,
) -> Result<Vec<WordContext>, Box<dyn std::error::Error>> {
    let file_content = read_file(file_path)?;
    let format = get_subtitle_format(file_path.extension(), file_content.as_bytes()).unwrap();
    let mut subtitle_file = parse_str(format, &file_content, 25.0).unwrap();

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
                println!("Triggered: {:?}", word_context);
                matches.push(word_context);
            }
        }
    }

    Ok(matches)
}

/// Main processing function that orchestrates the workflow.
fn process_files(
    subtitle_path: &Path,
    questions_path: &Path,
    trigger_word: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    // Parse markdown content
    let question_content = read_file(questions_path)?;
    let (sections, questions) = parse_markdown_content(&question_content)?;

    // Find matching subtitle lines
    let _matches = find_matching_subtitle_lines(subtitle_path, trigger_word)?;

    // Output results (replicating original behavior)
    println!("{:#?}{:#?}", questions, sections);

    Ok(())
}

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

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = std::env::var("GEMINI_API_KEY").expect("Set GEMINI_API_KEY environment variable");

    let mut client = Client::new(api_key).chat("gemini-2.5-flash");

    let markdown = include_str!("../questions.md");

    let (headings, questions) = parse_markdown_content(markdown)?;

    let pdf = "/home/miles/yep/downloads/2-fast-2-furious-2003.pdf";

    let pdfium = Pdfium::default();

    let mut document_text: String = String::new();

    // Load document
    let doc = pdfium.load_pdf_from_file("input.pdf", None)?;
    for (_, page) in doc.pages().iter().enumerate() {
        document_text.push_str(&page.text()?.all());
    }

    let prompt = format!(
        "Analyze this script for content warnings. For each ContentWarning type, determine if it occurs and provide context, regardless if the answer is No or not:\n\n{}\n\nReturn a JSON array with entries for each relevant warning found.",
        document_text
    );

    let response_schema = build_schema(questions);

    client.config_mut().temperature = Some(0.0);
    client.config_mut().response_mime_type = Some(String::from("application/json"));
    client.config_mut().response_schema = Some(response_schema);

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
