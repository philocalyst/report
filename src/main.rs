use std::{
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

struct TriggerContent {
    context: Option<String>, // The context or nuance (if any) behind the instance
    interval: Range<u64>,    // The time within the film/episode where this happens (in seconds)
}

#[derive(Debug)]
struct WordContext {
    context: Option<String>, // The context behind the usage
    interval: Range<u64>,    // The time within the film/episode where this happens (in seconds)
    speakers: Vec<String>,   // The person/character who vocalized the word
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
                let interest = WordContext {
                    context: Some(line),
                    interval: entry.timespan.start.secs() as u64..entry.timespan.end.secs() as u64,
                    speakers: Vec::new(),
                };
                println!("Triggered: {:?}", interest);
            }
        }
    }

    let out_bytes = subtitle_file.to_data().expect("failed to serialize");
    println!("{:#?}{:#?}", questions, sections);
}
