#[derive(Clone)]
pub struct Question {
    pub category: Category,
    pub content: &'static str,
}

pub const PROMPT: &'static str = r#"Avoid unneeded detail in your answers. Example bad: "Monica Lewinsky is caught under Bill Clinton's desk in 1998." Example good: "A woman is discovered under the sitting presidents desk.". The key is to provide the bear minimum amount of characterization. And the bare minimum from the perspective of someone who has never seen the content before. The characters position in the story is information too -- "the lead character" or "the lead characters husband". Understand that while spoilers of the provided script are unwelcome, should NEVER get in the way of providing accurate context for the trigger. Abstracting away details isn't necessairily in service of avoiding spoilers, but rather reducing noise in your outputted context. Because of that, you should NEVER remove a detail that is relevant to the trigger. Another thing is how you present and reason about implied actions. It's important that you begin any context that revolves around them with the qualifier that "it is implied" (or something similar). And be careful. For example, if a character appears in a cast, it doesn't exactly mean they broke their leg. If a question is asking if someone broke their leg then... that should be a no (but maybe with the context of that cast?). There needs to be a chain of reasoning. For stylistic inspiration for how you should write these, refer to those seen on the Common Sense media reviews. If there is no context to give, you should just output NULL. But a no value CAN have context."#;

#[derive(Clone)]
pub enum Category {
    Abandonment,
    Abuse,
    Political,
    Animal,
    Trauma,
    Supernatural,
    Vehicular,
    Tragedy,
    Assault,
    BodilyHarm,
    Children,
    Disability,
    Drugs,
    Fear,
    Gross,
    Queer,
    Religion,
    LawEnforcement,
    Social,
    Sickness,
    Violence,
    Plot,
    Discrimination,
    Relationships,
    Family,
    Sexism,
    Sex,
}

pub const QUESTIONS: [Question; 135] = [
    Question {
        category: Category::Abandonment,
        content: "Does a person leave without communicating their departure?",
    },
    Question {
        category: Category::Abandonment,
        content: "Does a person abduct an animal?",
    },
    Question {
        category: Category::Abandonment,
        content: "Does a parental figure abandon a child character?",
    },
    Question {
        category: Category::Abuse,
        content: "Does an abused character forgive the individual who abused them?",
    },
    Question {
        category: Category::Abuse,
        content: "Does a character manipulate another character's perception of reality?",
    },
    Question {
        category: Category::Abuse,
        content: "Does an abused character become an abuser themselves?",
    },
    Question {
        category: Category::Abuse,
        content: "Does a character persistently harass another?",
    },
    Question {
        category: Category::Abuse,
        content: "Does a character physically or emotionally harm a child?",
    },
    Question {
        category: Category::Family,
        content: "Does a character engage in violence against a partner or family member within the home?",
    },
    Question {
        category: Category::Discrimination,
        content: "Does a character brutalize a woman for public display?",
    },
    Question {
        category: Category::Abuse,
        content: "Does a character abuse another with a belt?",
    },
    Question {
        category: Category::Family,
        content: "Do parental figures exhibit abusive behavior towards a child character?",
    },
    Question {
        category: Category::Drugs,
        content: "Does a character exhibit compulsive engagement with a substance or behavior?",
    },
    Question {
        category: Category::Drugs,
        content: "Does a character obsess over consuming a drug (Alcohol or otherwise?)",
    },
    Question {
        category: Category::Drugs,
        content: "Does a character use illicit drugs?",
    },
    // Question {
    //     category: Category::Animal,
    //     content: "Did the production process harm any animals?",
    // },
    Question {
        category: Category::Animal,
        content: "Does an animal die?",
    },
    Question {
        category: Category::Animal,
        content: "Do characters abuse animals?",
    },
    Question {
        category: Category::Animal,
        content: "Is an animal harmed?",
    },
    Question {
        category: Category::Animal,
        content: "Do characters engage animals in organized fights?",
    },
    Question {
        category: Category::Supernatural,
        content: "Does a deceased animal appear?",
    },
    Question {
        category: Category::Animal,
        content: "Does an animal character express intense emotion?",
    },
    Question {
        category: Category::Animal,
        content: "Does a pet animal die?",
    },
    Question {
        category: Category::Animal,
        content: "Do conventionally scary animals(spiders, snakes, dragons, sharks, crocodiles, etc.) appear?",
    },
    Question {
        category: Category::Animal,
        content: "Do conventionally icky animals(insects, etc.) appear?",
    },
    Question {
        category: Category::Assault,
        content: "Do characters restrict another character's movement?",
    },
    Question {
        category: Category::Trauma,
        content: "Is a character a victim of a past sexual assault?",
    },
    Question {
        category: Category::Trauma,
        content: "Does a character sexually assault another character?",
    },
    Question {
        category: Category::Assault,
        content: "Does a character hold another character underwater?",
    },
    Question {
        category: Category::Assault,
        content: "Does a male character slap a woman character?",
    },
    Question {
        category: Category::Assault,
        content: "Does a character engage in sexual activity with a child character?",
    },
    Question {
        category: Category::Assault,
        content: "Does a character administer drugs to another character without their consent?",
    },
    Question {
        category: Category::Assault,
        content: "Do characters make jokes about assault (sexual or otherwise)?",
    },
    Question {
        category: Category::Assault,
        content: "Does a bully physically assault another character?",
    },
    Question {
        category: Category::Assault,
        content: "Does a character cover another character's mouth?",
    },
    Question {
        category: Category::Trauma,
        content: "Do characters mention rape?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character die from being crushed?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character experience trauma or mutilation to their genitals?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character's head get squashed?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character burn to death?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character experience mutilation to their fingers or toes?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character get buried alive?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character get stabbed?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character get choked?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Do characters consume human flesh?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character's body undergo grotesque transformation or injury?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character experience mutilation to their eyes?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Do characters experience bone dislocations?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does graphic and excessive depiction of blood and injury appear?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character experience mutilation to their throat?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Are any characters' hands damaged?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character die from asphyxiation?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character struggle to breathe?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character lose consciousness?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character break a bone?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Do characters inflict severe pain or suffering on another character?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character experience decapitation?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character experience amputation?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Are any characters' teeth damaged?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character fall down stairs?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character fall to their death?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character sustain an Achilles Tendon injury?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character engage in self-harm through shaving or cutting?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character experience a seizure?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character die by hanging?",
    },
    Question {
        category: Category::Children,
        content: "Does the depiction of a minor character contain sexual elements?",
    },
    Question {
        category: Category::Children,
        content: "Does a character abduct an infant?",
    },
    Question {
        category: Category::Children,
        content: "Does a child character die?",
    },
    Question {
        category: Category::Children,
        content: "Do bedbugs appear?",
    },
    Question {
        category: Category::Children,
        content: "Does a character voluntarily sacrifice their life?",
    },
    Question {
        category: Category::Plot,
        content: "Does a major character die?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character die?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a non-human character die?",
    },
    // Question {
    //     category: Category::Disability,
    //     content: "Does an able-bodied actor portray a disabled character?",
    // },
    Question {
        category: Category::Disability,
        content: "Do characters use the \"r-slur\"?",
    },
    Question {
        category: Category::Drugs,
        content: "Does a character experience a drug overdose?",
    },
    Question {
        category: Category::Family,
        content: "Does a parental figure die?",
    },
    Question {
        category: Category::Family,
        content: "Does a character engage in infidelity?",
    },
    Question {
        category: Category::Family,
        content: "Does a character destroy a child character's toy?",
    },
    Question {
        category: Category::Family,
        content: "Does a family member character die?",
    },
    Question {
        category: Category::Violence,
        content: "Does a character abduct another?",
    },
    Question {
        category: Category::Fear,
        content: "Does content depicting irregular clusters of holes appear?",
    },
    Question {
        category: Category::Fear,
        content: "Do mannequin characters appear?",
    },
    Question {
        category: Category::Fear,
        content: "Are any sharp objects featured?",
    },
    Question {
        category: Category::Fear,
        content: "Do clown-passing characters appear?",
    },
    Question {
        category: Category::Supernatural,
        content: "Does a character become possessed?",
    },
    Question {
        category: Category::Fear,
        content: "Does a character appear in a shower scene?",
    },
    Question {
        category: Category::Fear,
        content: "Do ghost characters appear?",
    },
    Question {
        category: Category::Fear,
        content: "Do sudden and unexpected frights occur?",
    },
    Question {
        category: Category::Gross,
        content: "Does a character wet or soil themselves?",
    },
    Question {
        category: Category::Gross,
        content: "Does a character fart?",
    },
    Question {
        category: Category::Gross,
        content: "Does a character consume another character?",
    },
    Question {
        category: Category::Gross,
        content: "Does a character vomit?",
    },
    Question {
        category: Category::Gross,
        content: "Does a character defecate on screen?",
    },
    Question {
        category: Category::Gross,
        content: "Does a character spit?",
    },
    Question {
        category: Category::Tragedy,
        content: "Do depictions of the September 11th attacks appear?",
    },
    Question {
        category: Category::LawEnforcement,
        content: "Does the content glorify or promote law enforcement?",
    },
    Question {
        category: Category::LawEnforcement,
        content: "Does a character experience incarceration?",
    },
    Question {
        category: Category::Queer,
        content: "Does a bisexual character engage in infidelity?",
    },
    Question {
        category: Category::Queer,
        content: "Does a trans person character receive a predatory depiction?",
    },
    Question {
        category: Category::Queer,
        content: "Do characters use transphobic slurs?",
    },
    Question {
        category: Category::Queer,
        content: "Do characters refer to a trans person character by their previous name?",
    },
    Question {
        category: Category::Queer,
        content: "Do characters reveal an LGBT+ person character's sexual orientation or gender identity without their consent?",
    },
    Question {
        category: Category::Queer,
        content: "Do characters use incorrect gender pronouns or terms for a character?",
    },
    Question {
        category: Category::Queer,
        content: "Do characters use homophobic slurs?",
    },
    Question {
        category: Category::Queer,
        content: "Does an LGBT person character die?",
    },
    Question {
        category: Category::Queer,
        content: "Do characters use hateful or discriminatory language?",
    },
    Question {
        category: Category::Discrimination,
        content: "Do characters wear blackface?",
    },
    Question {
        category: Category::Relationships,
        content: "Does a significant age difference exist between characters in a relationship?",
    },
    Question {
        category: Category::Religion,
        content: "Do demons or depictions of Hell appear?",
    },
    Question {
        category: Category::Religion,
        content: "Do characters discuss religion?",
    },
    Question {
        category: Category::Sex,
        content: "Does the content contain sexually suggestive or explicit material?",
    },
    Question {
        category: Category::Sex,
        content: "Does a character experience their first sexual intercourse?",
    },
    Question {
        category: Category::Sex,
        content: "Does the content feature BDSM (bondage, discipline, sadism, masochism) elements?",
    },
    Question {
        category: Category::Sex,
        content: "Do characters engage in incestuous relationships?",
    },
    Question {
        category: Category::Sex,
        content: "Do characters appear nude?",
    },
    Question {
        category: Category::Sex,
        content: "Does the content portray a character as an object of sexual desire?",
    },
    Question {
        category: Category::Sex,
        content: "Does the content feature sexual activity between a human and an animal?",
    },
    Question {
        category: Category::Discrimination,
        content: "Do characters ridicule a male character for crying?",
    },
    Question {
        category: Category::Sickness,
        content: "Does a character experience a stroke?",
    },
    Question {
        category: Category::Sickness,
        content: "Does a character live with a chronic illness?",
    },
    Question {
        category: Category::Sickness,
        content: "Does a character experience dementia or Alzheimer's disease?",
    },
    Question {
        category: Category::Sickness,
        content: "Does a character suffer from a terminal illness?",
    },
    Question {
        category: Category::Political,
        content: "Does the content promote conservative themes (abortion, anti-immigration, etc.)",
    },
    Question {
        category: Category::Political,
        content: "Do characters discuss or debate existentialism?",
    },
    Question {
        category: Category::Discrimination,
        content: "Do characters mock obesity?",
    },
    Question {
        category: Category::Social,
        content: "Is a character experiencing homelessness?",
    },
    Question {
        category: Category::Plot,
        content: "Do characters reveal the truth about Santa Claus (or similar figures)?",
    },
    Question {
        category: Category::Plot,
        content: "Do additional scenes appear after the main credits?",
    },
    Question {
        category: Category::Plot,
        content: "Does the story conclude with an unhappy ending?",
    },
    Question {
        category: Category::Vehicular,
        content: "Does a car hit a character?",
    },
    Question {
        category: Category::Vehicular,
        content: "Does a transporation vehicle crash?",
    },
    Question {
        category: Category::Vehicular,
        content: "Does a car honk or do tires screech?",
    },
    Question {
        category: Category::Violence,
        content: "Does a nuclear explosion occur?",
    },
    Question {
        category: Category::BodilyHarm,
        content: "Does a character drown?",
    },
    Question {
        category: Category::Violence,
        content: "Does blood or gore appear?",
    },
    Question {
        category: Category::Violence,
        content: "Does gun violence occur?",
    },
];
