#[derive(Clone, Debug)]
pub struct Question {
    pub category: Category,
    pub content: &'static str,
}

pub const PROMPT: &'static str = r#"Avoid unneeded detail in your answers. Example bad: "Monica Lewinsky is caught under Bill Clinton's desk in 1998." Example good: "A woman is discovered under the sitting presidents desk.". The key is to provide the bear minimum amount of characterization. And the bare minimum from the perspective of someone who has never seen the content before. The characters position in the story is information too -- "the lead character" or "the lead characters husband". Understand that while spoilers of the provided script are unwelcome, should NEVER get in the way of providing accurate context for the trigger. Abstracting away details isn't necessairily in service of avoiding spoilers, but rather reducing noise in your outputted context. Because of that, you should NEVER remove a detail that is relevant to the trigger. Another thing is how you present and reason about implied actions. It's important that you begin any context that revolves around them with the qualifier that "it is implied" (or something similar). And be careful. For example, if a character appears in a cast, it doesn't exactly mean they broke their leg. If a question is asking if someone broke their leg then... that should be a no (but maybe with the context of that cast?). There needs to be a chain of reasoning. For stylistic inspiration for how you should write these, refer to those seen on the Common Sense media reviews. If there is no context to give, you should just output NULL. But a no value CAN have context. Also that unless otherwise stated, assume that all of these questions are relevant only to what is DEPICTED on SCREEN. Keep the context if it is elluded to in some other way, but it would remain a NO. You don't need to add a \"This wasn't depicted\" to your outputted context, however, if you've already made it clear it wasn't earlier."#;

#[derive(Clone, Debug)]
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
    Discrimination,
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
    Relationships,
    Family,
    Sex,
}

#[derive(Clone)]
pub enum Trigger {
    PersonLeavesWithoutCommunication,
    PersonAbductsAnimal,
    ParentalFigureAbandonsChild,
    CharacterExpressesFeelingsOfAbandonment,
    AbusedCharacterForgivesAbuser,
    CharacterManipulatesPerceptionOfReality,
    CharacterManipulatesUsingGuiltOrEmotionalBlackmail,
    AbusedCharacterBecomesAbuser,
    CharacterPersistentlyHarasses,
    CharacterHarmsChild,
    CharacterEngagesInDomesticViolence,
    CharacterBrutalizesWomanForPublicDisplay,
    CharacterAbusesWithBelt,
    ParentalFiguresExhibitAbusiveBehaviorToChild,
    CharacterExhibitsCompulsiveSubstanceEngagement,
    CharacterObsessesOverDrugConsumption,
    CharacterUsesIllicitDrugs,
    AnimalDies,
    CharactersAbuseAnimals,
    AnimalIsHarmed,
    CharactersEngageAnimalsInOrganizedFights,
    DeceasedAnimalAppears,
    PetAnimalDies,
    ConventionallyScaryAnimalsAppear,
    ConventionallyIckyAnimalsAppear,
    CharactersRestrictMovement,
    CharacterIsVictimOfPastSexualAssault,
    CharacterSexuallyAssaultsAnother,
    CharacterHoldsAnotherUnderwater,
    MaleCharacterSlapsWoman,
    CharacterEngagesInSexualActivityWithChild,
    CharacterAdministersDrugsWithoutConsent,
    CharactersMakeJokesAboutAssault,
    BullyPhysicallyAssaultsAnother,
    CharacterCoversMouth,
    CharactersMentionRape,
    CharacterThreatensAnotherWithHarm,
    CharacterAttemptToPhysicallyAssaultButFail,
    CharacterThreatensAnotherWithWeapon,
    CharacterVerballyAssaultedOrThreatened,
    CharacterDiesFromBeingCrushed,
    CharacterExperiencesGenitalTraumaOrMutilation,
    CharactersHeadGetsSquashed,
    CharacterBurnsToDeath,
    CharacterExperiencesMutilationToFingersOrToes,
    CharacterGetsBuriedAlive,
    CharacterGetsStabbed,
    CharacterGetsChoked,
    CharactersConsumeHumanFlesh,
    CharactersBodyUndergoesGrotesqueTransformation,
    CharacterExperiencesMutilationToEyes,
    CharactersExperienceBoneDislocations,
    GraphicAndExcessiveDepictionOfBloodAndInjuryAppears,
    CharacterExperiencesMutilationToThroat,
    CharactersHandsDamaged,
    CharacterDiesFromAsphyxiation,
    CharacterStrugglesToBreathe,
    CharacterLosesConsciousness,
    CharacterBreaksBone,
    CharactersInflictSeverePainOrSuffering,
    CharacterExperiencesDecapitation,
    CharacterExperiencesAmputation,
    CharactersTeethDamaged,
    CharacterFallsDownStairs,
    CharacterFallsToTheirDeath,
    CharacterSustainsAnInjury,
    CharacterEngagesInSelfHarmThroughShavingOrCutting,
    CharacterExperiencesSeizure,
    CharacterDiesByHanging,
    CharacterGoesIntoShock,
    CharacterIsImpaled,
    CharacterLosesLimb,
    DepictionsOfInternalInjuries,
    CharacterSuffersSignificantBloodLoss,
    CharacterIsPoisoned,
    CharacterExperiencesLossOfHearingOrSight,
    DepictionOfMinorCharacterContainsSexualElements,
    CharacterAbductsInfant,
    ChildCharacterDies,
    BedbugsAppear,
    CharacterVoluntarilySacrificesLife,
    CharacterDies,
    NonHumanCharacterDies,
    ChildCharacterExhibitsDistressOrFear,
    ChildCharacterSeparatedFromCaregiver,
    ChildCharacterPutInDangerousSituation,
    ChildrenDepictedInUnsafeOrNeglectfulEnvironments,
    CharactersUseSlur,
    CharacterExperiencesDrugOverdose,
    CharactersExhibitAgeism,
    CharactersExhibitClassism,
    CharactersExhibitAbleism,
    DiscriminationBasedOnNationalityOrOrigin,
    DepictionsOfSystemicDiscrimination,
    ParentalFigureDies,
    CharacterEngagesInInfidelity,
    CharacterDestroysChildsToy,
    FamilyMemberCharacterDies,
    CharacterAbductsAnother,
    ContentDepictingIrregularClustersOfHolesAppears,
    MannequinCharactersAppear,
    SharpObjectsFeatured,
    ClownPassingCharactersAppear,
    CharacterBecomesPossessed,
    CharacterAppearsInShowerScene,
    GhostCharactersAppear,
    SuddenAndUnexpectedFrightsOccur,
    CreepyOrUnsettlingSoundsOccur,
    PsychologicalHorrorElementsAppear,
    DisturbingOrUnsettlingVisualsAppear,
    CharacterStalkedOrPursued,
    CharacterWetsOrSoilsThemselves,
    CharacterFarts,
    CharacterConsumesAnotherCharacter,
    CharacterVomits,
    CharacterDefecatesOnScreen,
    CharacterSpits,
    DepictionsOfSeptember11thAttacksAppear,
    ContentGlorifiesOrPromotesLawEnforcement,
    CharacterExperiencesIncarceration,
    BisexualCharacterEngagesInInfidelity,
    TransPersonCharacterReceivesPredatoryDepiction,
    CharactersReferToTransPersonByPreviousName,
    CharactersRevealLgbtPersonCharacterSexualOrientationOrGenderIdentityWithoutConsent,
    CharactersUseIncorrectGenderPronounsOrTerms,
    CharactersUseHomophobicSlurs,
    LgbtPersonCharacterDies,
    CharactersUseHatefulOrDiscriminatoryLanguage,
    CharactersWearBlackface,
    QueerCharacterOutedWithoutConsent,
    SignificantAgeDifferenceExistsInRelationship,
    DemonsOrDepictionsOfHellAppear,
    CharactersDiscussReligion,
    ReligiousRitualsOrCeremoniesDepicted,
    CharacterConvertedOrPressuredIntoReligion,
    ReligiousSymbolsOrArtifactsDepictedNegatively,
    ContentContainsSexuallySuggestiveOrExplicitMaterial,
    CharacterExperiencesFirstSexualIntercourse,
    ContentFeaturesBDSM,
    CharactersEngageInIncestuousRelationships,
    CharactersAppearNude,
    ContentPortraysCharacterAsObjectOfSexualDesire,
    Beastality,
    CharacterEngagesInProstitutionOrSexWork,
    InstancesOfSexualHarassmentNonAssault,
    DepictionOfNonConsensualSexualActivityImplied,
    SexualReferencesOrInnuendosMade,
    CharactersRidiculeMaleCharacterForCrying,
    CharacterExperiencesStroke,
    CharacterLivesWithChronicIllness,
    CharacterExperiencesDementiaOrAlzheimersDisease,
    CharacterSuffersFromTerminalIllness,
    CharacterContagiousOrQuarantined,
    DepictionsOfMedicalEmergencies,
    ContentPromotesConservativeThemes,
    CharactersDiscussOrDebateExistentialism,
    CharactersMockObesity,
    CharacterIsExperiencingHomelessness,
    CharacterExperiencesWithdrawalSymptoms,
    DepictionsOfDrugManufacturing,
    DrugDealingOrDistributionDepicted,
    DrugParaphernaliaShown,
    CharacterEncouragesAnotherToUseDrugs,
    CharactersRevealTruthAboutSantaClaus,
    AdditionalScenesAppearAfterMainCredits,
    StoryConcludesWithUnhappyEnding,
    StoryFeaturesMajorPlotTwist,
    StoryContainsAmbiguousEnding,
    UnreliableNarratorsAppear,
    StoryContainsTimeTravelOrAlternateRealities,
    CarHitsCharacter,
    TransportationVehicleCrash,
    CarHonksOrTiresScreech,
    NuclearExplosionOccurs,
    CharacterDrowns,
    BloodOrGoreAppears,
    GunViolenceOccurs,
    DepictionsOfLargeScaleNaturalDisasters,
    CharacterIntentionallyUsesVehicleAsWeapon,
    CharacterTrappedInVehicle,
    UnarmedCombatOrHandToHandFightingOccur,
    DepictionOfMassViolenceOrRiot,
    RomanticBreakupOrDivorceDepicted,
    ArgumentsOrConflictsWithinFamily,
    AdoptionOrFosterCareDepicted,
    CharacterDisownedByFamily,
    StrainedOrHostileRelationshipsDepicted,
    CharactersExperienceUnrequitedLove,
    PoliceBrutalityDepicted,
    FalseArrestsOrUnjustIncarcerationsDepicted,
    DisturbingMedicalProceduresDepicted,
    DepictionsOfExtremeHygieneIssues,
    DepictionOfCharacterGrievingLoss,
    CharacterExperiencesFlashbackRelatedToTrauma,
    MythologicalCreaturesAppear,
    MagicalAbilitiesOrSpellsAppear,
    InstancesOfUnexplainedPhenomena,
    CharacterExpressSymptomsOfPtsd,
}

impl Trigger {
    pub fn to_question(&self) -> Question {
        match self {
            Trigger::PersonLeavesWithoutCommunication => Question {
                category: Category::Abandonment,
                content: "Does a person leave permenantly without communicating?",
            },
            Trigger::PersonAbductsAnimal => Question {
                category: Category::Abandonment,
                content: "Does a person abduct an animal?",
            },
            Trigger::ParentalFigureAbandonsChild => Question {
                category: Category::Abandonment,
                content: "Does a parental figure abandon a child character?",
            },
            Trigger::CharacterExpressesFeelingsOfAbandonment => Question {
                category: Category::Abandonment,
                content: "Does a character express feelings of abandonment?",
            },
            Trigger::AbusedCharacterForgivesAbuser => Question {
                category: Category::Abuse,
                content: "Does an abused character forgive the individual who abused them?",
            },
            Trigger::CharacterManipulatesPerceptionOfReality => Question {
                category: Category::Abuse,
                content: "Does a character manipulate another character's perception of reality?",
            },
            Trigger::CharacterManipulatesUsingGuiltOrEmotionalBlackmail => Question {
                category: Category::Abuse,
                content: "Does a character manipulate another using guilt or emotional blackmail?",
            },
            Trigger::AbusedCharacterBecomesAbuser => Question {
                category: Category::Abuse,
                content: "Does an abused character become an abuser themselves?",
            },
            Trigger::CharacterPersistentlyHarasses => Question {
                category: Category::Abuse,
                content: "Does a character persistently harass another?",
            },
            Trigger::CharacterHarmsChild => Question {
                category: Category::Abuse,
                content: "Does a character physically or emotionally harm a child?",
            },
            Trigger::CharacterEngagesInDomesticViolence => Question {
                category: Category::Family,
                content: "Does a character engage in violence against a partner or family member within the home?",
            },
            Trigger::CharacterBrutalizesWomanForPublicDisplay => Question {
                category: Category::Discrimination,
                content: "Does a character brutalize a woman for public display?",
            },
            Trigger::CharacterAbusesWithBelt => Question {
                category: Category::Abuse,
                content: "Does a character abuse another with a belt?",
            },
            Trigger::ParentalFiguresExhibitAbusiveBehaviorToChild => Question {
                category: Category::Family,
                content: "Do parental figures exhibit abusive behavior towards a child character?",
            },
            Trigger::CharacterExhibitsCompulsiveSubstanceEngagement => Question {
                category: Category::Drugs,
                content: "Does a character exhibit compulsive engagement with a substance or behavior?",
            },
            Trigger::CharacterObsessesOverDrugConsumption => Question {
                category: Category::Drugs,
                content: "Does a character obsess over consuming a drug (Alcohol or otherwise?)",
            },
            Trigger::CharacterUsesIllicitDrugs => Question {
                category: Category::Drugs,
                content: "Does a character use illicit drugs?",
            },
            Trigger::AnimalDies => Question {
                category: Category::Animal,
                content: "Does an animal die?",
            },
            Trigger::CharactersAbuseAnimals => Question {
                category: Category::Animal,
                content: "Do characters abuse animals?",
            },
            Trigger::AnimalIsHarmed => Question {
                category: Category::Animal,
                content: "Is an animal harmed?",
            },
            Trigger::CharactersEngageAnimalsInOrganizedFights => Question {
                category: Category::Animal,
                content: "Do characters engage animals in organized fights?",
            },
            Trigger::DeceasedAnimalAppears => Question {
                category: Category::Supernatural,
                content: "Does a deceased animal appear?",
            },
            Trigger::PetAnimalDies => Question {
                category: Category::Animal,
                content: "Does a pet animal die?",
            },
            Trigger::ConventionallyScaryAnimalsAppear => Question {
                category: Category::Animal,
                content: "Do conventionally scary animals(spiders, snakes, dragons, sharks, crocodiles, etc.) appear?",
            },
            Trigger::ConventionallyIckyAnimalsAppear => Question {
                category: Category::Animal,
                content: "Do conventionally icky animals(insects, etc.) appear?",
            },
            Trigger::CharactersRestrictMovement => Question {
                category: Category::Assault,
                content: "Do characters restrict another character's movement?",
            },
            Trigger::CharacterIsVictimOfPastSexualAssault => Question {
                category: Category::Trauma,
                content: "Is a character a victim of a past sexual assault?",
            },
            Trigger::CharacterSexuallyAssaultsAnother => Question {
                category: Category::Trauma,
                content: "Does a character sexually assault another character?",
            },
            Trigger::CharacterHoldsAnotherUnderwater => Question {
                category: Category::Assault,
                content: "Does a character hold another character underwater?",
            },
            Trigger::MaleCharacterSlapsWoman => Question {
                category: Category::Assault,
                content: "Does a male character slap a woman character?",
            },
            Trigger::CharacterEngagesInSexualActivityWithChild => Question {
                category: Category::Assault,
                content: "Does a character engage in sexual activity with a child character?",
            },
            Trigger::CharacterAdministersDrugsWithoutConsent => Question {
                category: Category::Assault,
                content: "Does a character administer drugs to another character without their consent?",
            },
            Trigger::CharactersMakeJokesAboutAssault => Question {
                category: Category::Assault,
                content: "Do characters make jokes about assault (sexual or otherwise)?",
            },
            Trigger::BullyPhysicallyAssaultsAnother => Question {
                category: Category::Assault,
                content: "Does a bully physically assault another character?",
            },
            Trigger::CharacterCoversMouth => Question {
                category: Category::Assault,
                content: "Does a character cover another character's mouth?",
            },
            Trigger::CharactersMentionRape => Question {
                category: Category::Trauma,
                content: "Do characters mention rape?",
            },
            Trigger::CharacterThreatensAnotherWithHarm => Question {
                category: Category::Abuse,
                content: "Does a character threaten another with harm?",
            },
            Trigger::CharacterAttemptToPhysicallyAssaultButFail => Question {
                category: Category::Assault,
                content: "Does a character attempt to physically assault another but fail?",
            },
            Trigger::CharacterThreatensAnotherWithWeapon => Question {
                category: Category::Assault,
                content: "Does a character threaten another with a weapon?",
            },
            Trigger::CharacterVerballyAssaultedOrThreatened => Question {
                category: Category::Assault,
                content: "Is a character verbally assaulted/threatened?",
            },
            Trigger::CharacterDiesFromBeingCrushed => Question {
                category: Category::BodilyHarm,
                content: "Does a character die from being crushed?",
            },
            Trigger::CharacterExperiencesGenitalTraumaOrMutilation => Question {
                category: Category::BodilyHarm,
                content: "Does a character experience trauma or mutilation to their genitals?",
            },
            Trigger::CharactersHeadGetsSquashed => Question {
                category: Category::BodilyHarm,
                content: "Does a character's head get squashed?",
            },
            Trigger::CharacterBurnsToDeath => Question {
                category: Category::BodilyHarm,
                content: "Does a character burn to death?",
            },
            Trigger::CharacterExperiencesMutilationToFingersOrToes => Question {
                category: Category::BodilyHarm,
                content: "Does a character experience mutilation to their fingers or toes?",
            },
            Trigger::CharacterGetsBuriedAlive => Question {
                category: Category::BodilyHarm,
                content: "Does a character get buried alive?",
            },
            Trigger::CharacterGetsStabbed => Question {
                category: Category::BodilyHarm,
                content: "Does a character get stabbed?",
            },
            Trigger::CharacterGetsChoked => Question {
                category: Category::BodilyHarm,
                content: "Does a character get choked?",
            },
            Trigger::CharactersConsumeHumanFlesh => Question {
                category: Category::BodilyHarm,
                content: "Do characters consume human flesh?",
            },
            Trigger::CharactersBodyUndergoesGrotesqueTransformation => Question {
                category: Category::BodilyHarm,
                content: "Does a character's body undergo grotesque transformation?",
            },
            Trigger::CharacterExperiencesMutilationToEyes => Question {
                category: Category::BodilyHarm,
                content: "Does a character experience mutilation to their eyes?",
            },
            Trigger::CharactersExperienceBoneDislocations => Question {
                category: Category::BodilyHarm,
                content: "Do characters experience bone dislocations?",
            },
            Trigger::GraphicAndExcessiveDepictionOfBloodAndInjuryAppears => Question {
                category: Category::BodilyHarm,
                content: "Does graphic and excessive depiction of blood and injury appear?",
            },
            Trigger::CharacterExperiencesMutilationToThroat => Question {
                category: Category::BodilyHarm,
                content: "Does a character experience mutilation to their throat?",
            },
            Trigger::CharactersHandsDamaged => Question {
                category: Category::BodilyHarm,
                content: "Are any characters' hands damaged?",
            },
            Trigger::CharacterDiesFromAsphyxiation => Question {
                category: Category::BodilyHarm,
                content: "Does a character die from asphyxiation?",
            },
            Trigger::CharacterStrugglesToBreathe => Question {
                category: Category::BodilyHarm,
                content: "Does a character struggle to breathe?",
            },
            Trigger::CharacterLosesConsciousness => Question {
                category: Category::BodilyHarm,
                content: "Does a character lose consciousness?",
            },
            Trigger::CharacterBreaksBone => Question {
                category: Category::BodilyHarm,
                content: "Does a character break a bone?",
            },
            Trigger::CharactersInflictSeverePainOrSuffering => Question {
                category: Category::BodilyHarm,
                content: "Do characters inflict severe pain or suffering on another character?",
            },
            Trigger::CharacterExperiencesDecapitation => Question {
                category: Category::BodilyHarm,
                content: "Does a character experience decapitation?",
            },
            Trigger::CharacterExperiencesAmputation => Question {
                category: Category::BodilyHarm,
                content: "Does a character experience amputation?",
            },
            Trigger::CharactersTeethDamaged => Question {
                category: Category::BodilyHarm,
                content: "Are any characters' teeth damaged?",
            },
            Trigger::CharacterFallsDownStairs => Question {
                category: Category::BodilyHarm,
                content: "Does a character fall down stairs?",
            },
            Trigger::CharacterFallsToTheirDeath => Question {
                category: Category::BodilyHarm,
                content: "Does a character fall to their death?",
            },
            Trigger::CharacterSustainsAnInjury => Question {
                category: Category::BodilyHarm,
                content: "Does a character sustain an injury?",
            },
            Trigger::CharacterEngagesInSelfHarmThroughShavingOrCutting => Question {
                category: Category::BodilyHarm,
                content: "Does a character engage in self-harm through shaving or cutting?",
            },
            Trigger::CharacterExperiencesSeizure => Question {
                category: Category::BodilyHarm,
                content: "Does a character experience a seizure?",
            },
            Trigger::CharacterDiesByHanging => Question {
                category: Category::BodilyHarm,
                content: "Does a character die by hanging?",
            },
            Trigger::CharacterGoesIntoShock => Question {
                category: Category::BodilyHarm,
                content: "Does a character go into shock?",
            },
            Trigger::CharacterIsImpaled => Question {
                category: Category::BodilyHarm,
                content: "Is a character impaled?",
            },
            Trigger::CharacterLosesLimb => Question {
                category: Category::BodilyHarm,
                content: "Does a character lose a limb (without it being a formal 'amputation')?",
            },
            Trigger::DepictionsOfInternalInjuries => Question {
                category: Category::BodilyHarm,
                content: "Are there depictions of internal injuries?",
            },
            Trigger::CharacterSuffersSignificantBloodLoss => Question {
                category: Category::BodilyHarm,
                content: "Does a character suffer from significant blood loss (without it being 'graphic and excessive')?",
            },
            Trigger::CharacterIsPoisoned => Question {
                category: Category::BodilyHarm,
                content: "Is a character poisoned?",
            },
            Trigger::CharacterExperiencesLossOfHearingOrSight => Question {
                category: Category::BodilyHarm,
                content: "Does a character experience a loss of hearing or sight?",
            },
            Trigger::DepictionOfMinorCharacterContainsSexualElements => Question {
                category: Category::Children,
                content: "Does the depiction of a minor character contain sexual elements?",
            },
            Trigger::CharacterAbductsInfant => Question {
                category: Category::Children,
                content: "Does a character abduct an infant?",
            },
            Trigger::ChildCharacterDies => Question {
                category: Category::Children,
                content: "Does a child character die?",
            },
            Trigger::BedbugsAppear => Question {
                category: Category::Children,
                content: "Do bedbugs appear?",
            },
            Trigger::CharacterVoluntarilySacrificesLife => Question {
                category: Category::Children,
                content: "Does a character voluntarily sacrifice their life?",
            },
            Trigger::CharacterDies => Question {
                category: Category::BodilyHarm,
                content: "Does a character die?",
            },
            Trigger::NonHumanCharacterDies => Question {
                category: Category::BodilyHarm,
                content: "Does a non-human character die?",
            },
            Trigger::ChildCharacterExhibitsDistressOrFear => Question {
                category: Category::Children,
                content: "Does a child character exhibit distress or fear?",
            },
            Trigger::ChildCharacterSeparatedFromCaregiver => Question {
                category: Category::Children,
                content: "Is a child character separated from their primary caregiver?",
            },
            Trigger::ChildCharacterPutInDangerousSituation => Question {
                category: Category::Children,
                content: "Is a child character put in a dangerous situation?",
            },
            Trigger::ChildrenDepictedInUnsafeOrNeglectfulEnvironments => Question {
                category: Category::Children,
                content: "Are children depicted in unsafe or neglectful environments?",
            },
            Trigger::CharactersUseSlur => Question {
                category: Category::Discrimination,
                content: "Do characters use any slurs?",
            },
            Trigger::CharacterExperiencesDrugOverdose => Question {
                category: Category::Drugs,
                content: "Does a character experience a drug overdose?",
            },
            Trigger::CharactersExhibitAgeism => Question {
                category: Category::Discrimination,
                content: "Do characters exhibit ageism?",
            },
            Trigger::CharactersExhibitClassism => Question {
                category: Category::Discrimination,
                content: "Do characters exhibit classism?",
            },
            Trigger::CharactersExhibitAbleism => Question {
                category: Category::Discrimination,
                content: "Do characters exhibit ableism?",
            },
            Trigger::DiscriminationBasedOnNationalityOrOrigin => Question {
                category: Category::Discrimination,
                content: "Is there discrimination based on nationality or origin?",
            },
            Trigger::DepictionsOfSystemicDiscrimination => Question {
                category: Category::Discrimination,
                content: "Are there depictions of systemic discrimination?",
            },
            Trigger::ParentalFigureDies => Question {
                category: Category::Family,
                content: "Does a parental figure die?",
            },
            Trigger::CharacterEngagesInInfidelity => Question {
                category: Category::Family,
                content: "Does a character engage in infidelity?",
            },
            Trigger::CharacterDestroysChildsToy => Question {
                category: Category::Family,
                content: "Does a character destroy a child character's toy?",
            },
            Trigger::FamilyMemberCharacterDies => Question {
                category: Category::Family,
                content: "Does a family member character die?",
            },
            Trigger::CharacterAbductsAnother => Question {
                category: Category::Violence,
                content: "Does a character abduct another?",
            },
            Trigger::ContentDepictingIrregularClustersOfHolesAppears => Question {
                category: Category::Fear,
                content: "Does content depicting irregular clusters of holes appear?",
            },
            Trigger::MannequinCharactersAppear => Question {
                category: Category::Fear,
                content: "Do mannequin characters appear?",
            },
            Trigger::SharpObjectsFeatured => Question {
                category: Category::Fear,
                content: "Are any sharp objects featured?",
            },
            Trigger::ClownPassingCharactersAppear => Question {
                category: Category::Fear,
                content: "Do clown-passing characters appear?",
            },
            Trigger::CharacterBecomesPossessed => Question {
                category: Category::Supernatural,
                content: "Does a character become possessed?",
            },
            Trigger::CharacterAppearsInShowerScene => Question {
                category: Category::Fear,
                content: "Does a character appear in a shower scene?",
            },
            Trigger::GhostCharactersAppear => Question {
                category: Category::Fear,
                content: "Do ghost characters appear?",
            },
            Trigger::SuddenAndUnexpectedFrightsOccur => Question {
                category: Category::Fear,
                content: "Do sudden and unexpected frights occur?",
            },
            Trigger::CreepyOrUnsettlingSoundsOccur => Question {
                category: Category::Fear,
                content: "Do creepy or unsettling sounds occur?",
            },
            Trigger::PsychologicalHorrorElementsAppear => Question {
                category: Category::Fear,
                content: "Are there psychological horror elements?",
            },
            Trigger::DisturbingOrUnsettlingVisualsAppear => Question {
                category: Category::Fear,
                content: "Do disturbing or unsettling visuals appear?",
            },
            Trigger::CharacterStalkedOrPursued => Question {
                category: Category::Fear,
                content: "Is a character stalked or pursued?",
            },
            Trigger::CharacterWetsOrSoilsThemselves => Question {
                category: Category::Gross,
                content: "Does a character wet or soil themselves?",
            },
            Trigger::CharacterFarts => Question {
                category: Category::Gross,
                content: "Does a character fart?",
            },
            Trigger::CharacterConsumesAnotherCharacter => Question {
                category: Category::Gross,
                content: "Does a character consume another character?",
            },
            Trigger::CharacterVomits => Question {
                category: Category::Gross,
                content: "Does a character vomit?",
            },
            Trigger::CharacterDefecatesOnScreen => Question {
                category: Category::Gross,
                content: "Does a character defecate on screen?",
            },
            Trigger::CharacterSpits => Question {
                category: Category::Gross,
                content: "Does a character spit?",
            },
            Trigger::DepictionsOfSeptember11thAttacksAppear => Question {
                category: Category::Tragedy,
                content: "Do depictions of the September 11th attacks appear?",
            },
            Trigger::ContentGlorifiesOrPromotesLawEnforcement => Question {
                category: Category::LawEnforcement,
                content: "Does the content glorify or promote law enforcement?",
            },
            Trigger::CharacterExperiencesIncarceration => Question {
                category: Category::LawEnforcement,
                content: "Does a character experience incarceration?",
            },
            Trigger::PoliceBrutalityDepicted => Question {
                category: Category::LawEnforcement,
                content: "Is police brutality depicted?",
            },
            Trigger::FalseArrestsOrUnjustIncarcerationsDepicted => Question {
                category: Category::LawEnforcement,
                content: "Are false arrests or unjust incarcerations depicted?",
            },
            Trigger::BisexualCharacterEngagesInInfidelity => Question {
                category: Category::Queer,
                content: "Does a bisexual character engage in infidelity?",
            },
            Trigger::TransPersonCharacterReceivesPredatoryDepiction => Question {
                category: Category::Queer,
                content: "Does a trans person character receive a predatory depiction?",
            },
            Trigger::CharactersReferToTransPersonByPreviousName => Question {
                category: Category::Queer,
                content: "Do characters refer to a trans person character by their dead name?",
            },
            Trigger::CharactersRevealLgbtPersonCharacterSexualOrientationOrGenderIdentityWithoutConsent => Question {
                category: Category::Queer,
                content: "Do characters reveal an LGBT+ person character's sexual orientation or gender identity without their consent?",
            },
            Trigger::CharactersUseIncorrectGenderPronounsOrTerms => Question {
                category: Category::Queer,
                content: "Do characters use incorrect gender pronouns or terms for a character?",
            },
            Trigger::CharactersUseHomophobicSlurs => Question {
                category: Category::Queer,
                content: "Do characters use homophobic slurs?",
            },
            Trigger::LgbtPersonCharacterDies => Question {
                category: Category::Queer,
                content: "Does an LGBT person character die?",
            },
            Trigger::CharactersUseHatefulOrDiscriminatoryLanguage => Question {
                category: Category::Queer,
                content: "Do characters use hateful or discriminatory language?",
            },
            Trigger::CharactersWearBlackface => Question {
                category: Category::Discrimination,
                content: "Do characters wear blackface?",
            },
            Trigger::QueerCharacterOutedWithoutConsent => Question {
                category: Category::Queer,
                content: "Is a queer character outed without their consent?",
            },
            Trigger::SignificantAgeDifferenceExistsInRelationship => Question {
                category: Category::Relationships,
                content: "Does a significant age difference exist between characters in a relationship?",
            },
            Trigger::DemonsOrDepictionsOfHellAppear => Question {
                category: Category::Religion,
                content: "Do demons or depictions of Hell appear?",
            },
            Trigger::CharactersDiscussReligion => Question {
                category: Category::Religion,
                content: "Do characters discuss religion?",
            },
            Trigger::ReligiousRitualsOrCeremoniesDepicted => Question {
                category: Category::Religion,
                content: "Are religious rituals or ceremonies depicted?",
            },
            Trigger::CharacterConvertedOrPressuredIntoReligion => Question {
                category: Category::Religion,
                content: "Is a character converted or pressured into a religion?",
            },
            Trigger::ReligiousSymbolsOrArtifactsDepictedNegatively => Question {
                category: Category::Religion,
                content: "Are religious symbols or artifacts depicted in a negative light?",
            },
            Trigger::ContentContainsSexuallySuggestiveOrExplicitMaterial => Question {
                category: Category::Sex,
                content: "Does the content contain sexually suggestive or explicit material?",
            },
            Trigger::CharacterExperiencesFirstSexualIntercourse => Question {
                category: Category::Sex,
                content: "Does a character experience their first sexual intercourse?",
            },
            Trigger::ContentFeaturesBDSM => Question {
                category: Category::Sex,
                content: "Does the content feature BDSM (bondage, discipline, sadism, masochism) elements?",
            },
            Trigger::CharactersEngageInIncestuousRelationships => Question {
                category: Category::Sex,
                content: "Do characters engage in incestuous relationships?",
            },
            Trigger::CharactersAppearNude => Question {
                category: Category::Sex,
                content: "Do characters appear nude?",
            },
            Trigger::ContentPortraysCharacterAsObjectOfSexualDesire => Question {
                category: Category::Sex,
                content: "Does the content portray a character as an object of sexual desire?",
            },
            Trigger::Beastality => Question {
                category: Category::Sex,
                content: "Does the content feature sexual activity between a human and an animal?",
            },
            Trigger::CharacterEngagesInProstitutionOrSexWork => Question {
                category: Category::Sex,
                content: "Does a character engage in prostitution or sex work?",
            },
            Trigger::InstancesOfSexualHarassmentNonAssault => Question {
                category: Category::Sex,
                content: "Are there instances of sexual harassment (non-assault)?",
            },
            Trigger::DepictionOfNonConsensualSexualActivityImplied => Question {
                category: Category::Sex,
                content: "Is there depiction of non-consensual sexual activity (implied, not explicit assault)?",
            },
            Trigger::SexualReferencesOrInnuendosMade => Question {
                category: Category::Sex,
                content: "Are sexual references or innuendos made?",
            },
            Trigger::CharactersRidiculeMaleCharacterForCrying => Question {
                category: Category::Discrimination,
                content: "Do characters ridicule a male character for crying?",
            },
            Trigger::CharacterExperiencesStroke => Question {
                category: Category::Sickness,
                content: "Does a character experience a stroke?",
            },
            Trigger::CharacterLivesWithChronicIllness => Question {
                category: Category::Sickness,
                content: "Does a character live with a chronic illness?",
            },
            Trigger::CharacterExperiencesDementiaOrAlzheimersDisease => Question {
                category: Category::Sickness,
                content: "Does a character experience dementia or Alzheimer's disease?",
            },
            Trigger::CharacterSuffersFromTerminalIllness => Question {
                category: Category::Sickness,
                content: "Does a character suffer from a terminal illness?",
            },
            Trigger::CharacterContagiousOrQuarantined => Question {
                category: Category::Sickness,
                content: "Is a character contagious or quarantined?",
            },
            Trigger::DepictionsOfMedicalEmergencies => Question {
                category: Category::Sickness,
                content: "Are there depictions of medical emergencies?",
            },
            Trigger::ContentPromotesConservativeThemes => Question {
                category: Category::Political,
                content: "Does the content promote conservative themes (abortion, anti-immigration, etc.)",
            },
            Trigger::CharactersDiscussOrDebateExistentialism => Question {
                category: Category::Political,
                content: "Do characters discuss or debate existentialism?",
            },
            Trigger::CharactersMockObesity => Question {
                category: Category::Discrimination,
                content: "Do characters mock obesity?",
            },
            Trigger::CharacterIsExperiencingHomelessness => Question {
                category: Category::Social,
                content: "Is a character experiencing homelessness?",
            },
            Trigger::CharacterExperiencesWithdrawalSymptoms => Question {
                category: Category::Drugs,
                content: "Does a character experience withdrawal symptoms?",
            },
            Trigger::DepictionsOfDrugManufacturing => Question {
                category: Category::Drugs,
                content: "Are there depictions of drug manufacturing?",
            },
            Trigger::DrugDealingOrDistributionDepicted => Question {
                category: Category::Drugs,
                content: "Is drug dealing or distribution depicted?",
            },
            Trigger::DrugParaphernaliaShown => Question {
                category: Category::Drugs,
                content: "Is drug paraphernalia shown?",
            },
            Trigger::CharacterEncouragesAnotherToUseDrugs => Question {
                category: Category::Drugs,
                content: "Does a character encourage another to use drugs?",
            },
            Trigger::CharactersRevealTruthAboutSantaClaus => Question {
                category: Category::Plot,
                content: "Do characters reveal the truth about Santa Claus (or similar figures)?",
            },
            Trigger::AdditionalScenesAppearAfterMainCredits => Question {
                category: Category::Plot,
                content: "Do additional scenes appear after the main credits?",
            },
            Trigger::StoryConcludesWithUnhappyEnding => Question {
                category: Category::Plot,
                content: "Does the story conclude with an unhappy ending?",
            },
            Trigger::StoryFeaturesMajorPlotTwist => Question {
                category: Category::Plot,
                content: "Does the story feature a major plot twist?",
            },
            Trigger::StoryContainsAmbiguousEnding => Question {
                category: Category::Plot,
                content: "Does the story contain an ambiguous ending?",
            },
            Trigger::UnreliableNarratorsAppear => Question {
                category: Category::Plot,
                content: "Are there unreliable narrators?",
            },
            Trigger::StoryContainsTimeTravelOrAlternateRealities => Question {
                category: Category::Plot,
                content: "Does the story contain time travel or alternate realities?",
            },
            Trigger::CarHitsCharacter => Question {
                category: Category::Vehicular,
                content: "Does a car hit a character?",
            },
            Trigger::TransportationVehicleCrash => Question {
                category: Category::Vehicular,
                content: "Does a transporation vehicle crash?",
            },
            Trigger::CarHonksOrTiresScreech => Question {
                category: Category::Vehicular,
                content: "Does a car honk or do tires screech?",
            },
            Trigger::DepictionsOfLargeScaleNaturalDisasters => Question {
                category: Category::Tragedy,
                content: "Are there depictions of large-scale natural disasters?",
            },
            Trigger::CharacterIntentionallyUsesVehicleAsWeapon => Question {
                category: Category::Vehicular,
                content: "Does a character intentionally use a vehicle as a weapon?",
            },
            Trigger::CharacterTrappedInVehicle => Question {
                category: Category::Vehicular,
                content: "Is a character trapped in a vehicle?",
            },
            Trigger::NuclearExplosionOccurs => Question {
                category: Category::Violence,
                content: "Does a nuclear explosion occur?",
            },
            Trigger::CharacterDrowns => Question {
                category: Category::BodilyHarm,
                content: "Does a character drown?",
            },
            Trigger::BloodOrGoreAppears => Question {
                category: Category::Violence,
                content: "Does blood or gore appear?",
            },
            Trigger::GunViolenceOccurs => Question {
                category: Category::Violence,
                content: "Does gun violence occur?",
            },
            Trigger::UnarmedCombatOrHandToHandFightingOccur => Question {
                category: Category::Violence,
                content: "Does unarmed combat or hand-to-hand fighting occur?",
            },
            Trigger::DepictionOfMassViolenceOrRiot => Question {
                category: Category::Violence,
                content: "Is there a depiction of mass violence or riot?",
            },
            Trigger::RomanticBreakupOrDivorceDepicted => Question {
                category: Category::Relationships,
                content: "Is there depiction of romantic breakup or divorce?",
            },
            Trigger::ArgumentsOrConflictsWithinFamily => Question {
                category: Category::Family,
                content: "Are there arguments or conflicts within a family?",
            },
            Trigger::AdoptionOrFosterCareDepicted => Question {
                category: Category::Family,
                content: "Is there adoption or foster care depicted?",
            },
            Trigger::CharacterDisownedByFamily => Question {
                category: Category::Family,
                content: "Is a character disowned by their family?",
            },
            Trigger::StrainedOrHostileRelationshipsDepicted => Question {
                category: Category::Relationships,
                content: "Are there strained or hostile relationships depicted?",
            },
            Trigger::CharactersExperienceUnrequitedLove => Question {
                category: Category::Relationships,
                content: "Do characters experience unrequited love?",
            },
            Trigger::CharacterExperiencesFlashbackRelatedToTrauma => Question {
                category: Category::Trauma,
                content: "Does a character experience a flashback related to trauma?",
            },
            Trigger::CharacterExpressSymptomsOfPtsd => Question {
                category: Category::Trauma,
                content: "Does a character express symptoms of PTSD?",
            },
            Trigger::DepictionOfCharacterGrievingLoss => Question {
                category: Category::Trauma,
                content: "Is there a depiction of a character grieving a loss?",
            },
            Trigger::MagicalAbilitiesOrSpellsAppear => Question {
                category: Category::Supernatural,
                content: "Do magical abilities or spells appear?",
            },
            Trigger::MythologicalCreaturesAppear => Question {
                category: Category::Supernatural,
                content: "Do mythological creatures appear?",
            },
            Trigger::InstancesOfUnexplainedPhenomena => Question {
                category: Category::Supernatural,
                content: "Are there instances of unexplained phenomena?",
            },
            Trigger::DisturbingMedicalProceduresDepicted => Question {
                category: Category::Gross,
                content: "Are there disturbing medical procedures depicted?",
            },
            Trigger::DepictionsOfExtremeHygieneIssues => Question {
                category: Category::Gross,
                content: "Are there depictions of extreme hygiene issues?",
            },
        }
    }
}
use std::str::FromStr;

impl FromStr for Trigger {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "PersonLeavesWithoutCommunication" => {
                Ok(Trigger::PersonLeavesWithoutCommunication)
            }
            "PersonAbductsAnimal" => Ok(Trigger::PersonAbductsAnimal),
            "ParentalFigureAbandonsChild" => Ok(Trigger::ParentalFigureAbandonsChild),
            "CharacterExpressesFeelingsOfAbandonment" => {
                Ok(Trigger::CharacterExpressesFeelingsOfAbandonment)
            }
            "AbusedCharacterForgivesAbuser" => Ok(Trigger::AbusedCharacterForgivesAbuser),
            "CharacterManipulatesPerceptionOfReality" => {
                Ok(Trigger::CharacterManipulatesPerceptionOfReality)
            }
            "CharacterManipulatesUsingGuiltOrEmotionalBlackmail" => {
                Ok(Trigger::CharacterManipulatesUsingGuiltOrEmotionalBlackmail)
            }
            "AbusedCharacterBecomesAbuser" => Ok(Trigger::AbusedCharacterBecomesAbuser),
            "CharacterPersistentlyHarasses" => Ok(Trigger::CharacterPersistentlyHarasses),
            "CharacterHarmsChild" => Ok(Trigger::CharacterHarmsChild),
            "CharacterEngagesInDomesticViolence" => {
                Ok(Trigger::CharacterEngagesInDomesticViolence)
            }
            "CharacterBrutalizesWomanForPublicDisplay" => {
                Ok(Trigger::CharacterBrutalizesWomanForPublicDisplay)
            }
            "CharacterAbusesWithBelt" => Ok(Trigger::CharacterAbusesWithBelt),
            "ParentalFiguresExhibitAbusiveBehaviorToChild" => {
                Ok(Trigger::ParentalFiguresExhibitAbusiveBehaviorToChild)
            }
            "CharacterExhibitsCompulsiveSubstanceEngagement" => {
                Ok(Trigger::CharacterExhibitsCompulsiveSubstanceEngagement)
            }
            "CharacterObsessesOverDrugConsumption" => {
                Ok(Trigger::CharacterObsessesOverDrugConsumption)
            }
            "CharacterUsesIllicitDrugs" => Ok(Trigger::CharacterUsesIllicitDrugs),
            "AnimalDies" => Ok(Trigger::AnimalDies),
            "CharactersAbuseAnimals" => Ok(Trigger::CharactersAbuseAnimals),
            "AnimalIsHarmed" => Ok(Trigger::AnimalIsHarmed),
            "CharactersEngageAnimalsInOrganizedFights" => {
                Ok(Trigger::CharactersEngageAnimalsInOrganizedFights)
            }
            "DeceasedAnimalAppears" => Ok(Trigger::DeceasedAnimalAppears),
            "PetAnimalDies" => Ok(Trigger::PetAnimalDies),
            "ConventionallyScaryAnimalsAppear" => {
                Ok(Trigger::ConventionallyScaryAnimalsAppear)
            }
            "ConventionallyIckyAnimalsAppear" => {
                Ok(Trigger::ConventionallyIckyAnimalsAppear)
            }
            "CharactersRestrictMovement" => Ok(Trigger::CharactersRestrictMovement),
            "CharacterIsVictimOfPastSexualAssault" => {
                Ok(Trigger::CharacterIsVictimOfPastSexualAssault)
            }
            "CharacterSexuallyAssaultsAnother" => {
                Ok(Trigger::CharacterSexuallyAssaultsAnother)
            }
            "CharacterHoldsAnotherUnderwater" => {
                Ok(Trigger::CharacterHoldsAnotherUnderwater)
            }
            "MaleCharacterSlapsWoman" => Ok(Trigger::MaleCharacterSlapsWoman),
            "CharacterEngagesInSexualActivityWithChild" => {
                Ok(Trigger::CharacterEngagesInSexualActivityWithChild)
            }
            "CharacterAdministersDrugsWithoutConsent" => {
                Ok(Trigger::CharacterAdministersDrugsWithoutConsent)
            }
            "CharactersMakeJokesAboutAssault" => {
                Ok(Trigger::CharactersMakeJokesAboutAssault)
            }
            "BullyPhysicallyAssaultsAnother" => Ok(Trigger::BullyPhysicallyAssaultsAnother),
            "CharacterCoversMouth" => Ok(Trigger::CharacterCoversMouth),
            "CharactersMentionRape" => Ok(Trigger::CharactersMentionRape),
            "CharacterThreatensAnotherWithHarm" => Ok(Trigger::CharacterThreatensAnotherWithHarm),
            "CharacterAttemptToPhysicallyAssaultButFail" => {
                Ok(Trigger::CharacterAttemptToPhysicallyAssaultButFail)
            }
            "CharacterThreatensAnotherWithWeapon" => {
                Ok(Trigger::CharacterThreatensAnotherWithWeapon)
            }
            "CharacterVerballyAssaultedOrThreatened" => {
                Ok(Trigger::CharacterVerballyAssaultedOrThreatened)
            }
            "CharacterDiesFromBeingCrushed" => Ok(Trigger::CharacterDiesFromBeingCrushed),
            "CharacterExperiencesGenitalTraumaOrMutilation" => {
                Ok(Trigger::CharacterExperiencesGenitalTraumaOrMutilation)
            }
            "CharactersHeadGetsSquashed" => Ok(Trigger::CharactersHeadGetsSquashed),
            "CharacterBurnsToDeath" => Ok(Trigger::CharacterBurnsToDeath),
            "CharacterExperiencesMutilationToFingersOrToes" => {
                Ok(Trigger::CharacterExperiencesMutilationToFingersOrToes)
            }
            "CharacterGetsBuriedAlive" => Ok(Trigger::CharacterGetsBuriedAlive),
            "CharacterGetsStabbed" => Ok(Trigger::CharacterGetsStabbed),
            "CharacterGetsChoked" => Ok(Trigger::CharacterGetsChoked),
            "CharactersConsumeHumanFlesh" => Ok(Trigger::CharactersConsumeHumanFlesh),
            "CharactersBodyUndergoesGrotesqueTransformationOrInjury" => {
                Ok(Trigger::CharactersBodyUndergoesGrotesqueTransformation)
            }
            "CharacterExperiencesMutilationToEyes" => {
                Ok(Trigger::CharacterExperiencesMutilationToEyes)
            }
            "CharactersExperienceBoneDislocations" => {
                Ok(Trigger::CharactersExperienceBoneDislocations)
            }
            "GraphicAndExcessiveDepictionOfBloodAndInjuryAppears" => {
                Ok(Trigger::GraphicAndExcessiveDepictionOfBloodAndInjuryAppears)
            }
            "CharacterExperiencesMutilationToThroat" => {
                Ok(Trigger::CharacterExperiencesMutilationToThroat)
            }
            "CharactersHandsDamaged" => Ok(Trigger::CharactersHandsDamaged),
            "CharacterDiesFromAsphyxiation" => Ok(Trigger::CharacterDiesFromAsphyxiation),
            "CharacterStrugglesToBreathe" => Ok(Trigger::CharacterStrugglesToBreathe),
            "CharacterLosesConsciousness" => Ok(Trigger::CharacterLosesConsciousness),
            "CharacterBreaksBone" => Ok(Trigger::CharacterBreaksBone),
            "CharactersInflictSeverePainOrSuffering" => {
                Ok(Trigger::CharactersInflictSeverePainOrSuffering)
            }
            "CharacterExperiencesDecapitation" => {
                Ok(Trigger::CharacterExperiencesDecapitation)
            }
            "CharacterExperiencesAmputation" => Ok(Trigger::CharacterExperiencesAmputation),
            "CharactersTeethDamaged" => Ok(Trigger::CharactersTeethDamaged),
            "CharacterFallsDownStairs" => Ok(Trigger::CharacterFallsDownStairs),
            "CharacterFallsToTheirDeath" => Ok(Trigger::CharacterFallsToTheirDeath),
            "CharacterSustainsAchillesTendonInjury" => {
                Ok(Trigger::CharacterSustainsAnInjury)
            }
            "CharacterEngagesInSelfHarmThroughShavingOrCutting" => {
                Ok(Trigger::CharacterEngagesInSelfHarmThroughShavingOrCutting)
            }
            "CharacterExperiencesSeizure" => Ok(Trigger::CharacterExperiencesSeizure),
            "CharacterDiesByHanging" => Ok(Trigger::CharacterDiesByHanging),
            "CharacterGoesIntoShock" => Ok(Trigger::CharacterGoesIntoShock),
            "CharacterIsImpaled" => Ok(Trigger::CharacterIsImpaled),
            "CharacterLosesLimb" => Ok(Trigger::CharacterLosesLimb),
            "DepictionsOfInternalInjuries" => Ok(Trigger::DepictionsOfInternalInjuries),
            "CharacterSuffersSignificantBloodLoss" => {
                Ok(Trigger::CharacterSuffersSignificantBloodLoss)
            }
            "CharacterIsPoisoned" => Ok(Trigger::CharacterIsPoisoned),
            "CharacterExperiencesLossOfHearingOrSight" => {
                Ok(Trigger::CharacterExperiencesLossOfHearingOrSight)
            }
            "DepictionOfMinorCharacterContainsSexualElements" => {
                Ok(Trigger::DepictionOfMinorCharacterContainsSexualElements)
            }
            "CharacterAbductsInfant" => Ok(Trigger::CharacterAbductsInfant),
            "ChildCharacterDies" => Ok(Trigger::ChildCharacterDies),
            "BedbugsAppear" => Ok(Trigger::BedbugsAppear),
            "CharacterVoluntarilySacrificesLife" => {
                Ok(Trigger::CharacterVoluntarilySacrificesLife)
            }
            "CharacterDies" => Ok(Trigger::CharacterDies),
            "NonHumanCharacterDies" => Ok(Trigger::NonHumanCharacterDies),
            "ChildCharacterExhibitsDistressOrFear" => {
                Ok(Trigger::ChildCharacterExhibitsDistressOrFear)
            }
            "ChildCharacterSeparatedFromCaregiver" => {
                Ok(Trigger::ChildCharacterSeparatedFromCaregiver)
            }
            "ChildCharacterPutInDangerousSituation" => {
                Ok(Trigger::ChildCharacterPutInDangerousSituation)
            }
            "ChildrenDepictedInUnsafeOrNeglectfulEnvironments" => {
                Ok(Trigger::ChildrenDepictedInUnsafeOrNeglectfulEnvironments)
            }
            "CharactersUseRSlur" => Ok(Trigger::CharactersUseSlur),
            "CharacterExperiencesDrugOverdose" => Ok(Trigger::CharacterExperiencesDrugOverdose),
            "CharactersExhibitAgeism" => Ok(Trigger::CharactersExhibitAgeism),
            "CharactersExhibitClassism" => Ok(Trigger::CharactersExhibitClassism),
            "CharactersExhibitAbleism" => Ok(Trigger::CharactersExhibitAbleism),
            "DiscriminationBasedOnNationalityOrOrigin" => {
                Ok(Trigger::DiscriminationBasedOnNationalityOrOrigin)
            }
            "DepictionsOfSystemicDiscrimination" => {
                Ok(Trigger::DepictionsOfSystemicDiscrimination)
            }
            "ParentalFigureDies" => Ok(Trigger::ParentalFigureDies),
            "CharacterEngagesInInfidelity" => Ok(Trigger::CharacterEngagesInInfidelity),
            "CharacterDestroysChildsToy" => Ok(Trigger::CharacterDestroysChildsToy),
            "FamilyMemberCharacterDies" => Ok(Trigger::FamilyMemberCharacterDies),
            "CharacterAbductsAnother" => Ok(Trigger::CharacterAbductsAnother),
            "ContentDepictingIrregularClustersOfHolesAppears" => {
                Ok(Trigger::ContentDepictingIrregularClustersOfHolesAppears)
            }
            "MannequinCharactersAppear" => Ok(Trigger::MannequinCharactersAppear),
            "SharpObjectsFeatured" => Ok(Trigger::SharpObjectsFeatured),
            "ClownPassingCharactersAppear" => Ok(Trigger::ClownPassingCharactersAppear),
            "CharacterBecomesPossessed" => Ok(Trigger::CharacterBecomesPossessed),
            "CharacterAppearsInShowerScene" => Ok(Trigger::CharacterAppearsInShowerScene),
            "GhostCharactersAppear" => Ok(Trigger::GhostCharactersAppear),
            "SuddenAndUnexpectedFrightsOccur" => Ok(Trigger::SuddenAndUnexpectedFrightsOccur),
            "CreepyOrUnsettlingSoundsOccur" => Ok(Trigger::CreepyOrUnsettlingSoundsOccur),
            "PsychologicalHorrorElementsAppear" => {
                Ok(Trigger::PsychologicalHorrorElementsAppear)
            }
            "DisturbingOrUnsettlingVisualsAppear" => {
                Ok(Trigger::DisturbingOrUnsettlingVisualsAppear)
            }
            "CharacterStalkedOrPursued" => Ok(Trigger::CharacterStalkedOrPursued),
            "CharacterWetsOrSoilsThemselves" => Ok(Trigger::CharacterWetsOrSoilsThemselves),
            "CharacterFarts" => Ok(Trigger::CharacterFarts),
            "CharacterConsumesAnotherCharacter" => {
                Ok(Trigger::CharacterConsumesAnotherCharacter)
            }
            "CharacterVomits" => Ok(Trigger::CharacterVomits),
            "CharacterDefecatesOnScreen" => Ok(Trigger::CharacterDefecatesOnScreen),
            "CharacterSpits" => Ok(Trigger::CharacterSpits),
            "DepictionsOfSeptember11thAttacksAppear" => {
                Ok(Trigger::DepictionsOfSeptember11thAttacksAppear)
            }
            "ContentGlorifiesOrPromotesLawEnforcement" => {
                Ok(Trigger::ContentGlorifiesOrPromotesLawEnforcement)
            }
            "CharacterExperiencesIncarceration" => {
                Ok(Trigger::CharacterExperiencesIncarceration)
            }
            "PoliceBrutalityDepicted" => Ok(Trigger::PoliceBrutalityDepicted),
            "FalseArrestsOrUnjustIncarcerationsDepicted" => {
                Ok(Trigger::FalseArrestsOrUnjustIncarcerationsDepicted)
            }
            "BisexualCharacterEngagesInInfidelity" => {
                Ok(Trigger::BisexualCharacterEngagesInInfidelity)
            }
            "TransPersonCharacterReceivesPredatoryDepiction" => {
                Ok(Trigger::TransPersonCharacterReceivesPredatoryDepiction)
            }
            "CharactersReferToTransPersonByPreviousName" => {
                Ok(Trigger::CharactersReferToTransPersonByPreviousName)
            }
            "CharactersRevealLgbtPersonCharacterSexualOrientationOrGenderIdentityWithoutConsent" => {
                Ok(Trigger::
                    CharactersRevealLgbtPersonCharacterSexualOrientationOrGenderIdentityWithoutConsent)
            }
            "CharactersUseIncorrectGenderPronounsOrTerms" => {
                Ok(Trigger::CharactersUseIncorrectGenderPronounsOrTerms)
            }
            "CharactersUseHomophobicSlurs" => Ok(Trigger::CharactersUseHomophobicSlurs),
            "LgbtPersonCharacterDies" => Ok(Trigger::LgbtPersonCharacterDies),
            "CharactersUseHatefulOrDiscriminatoryLanguage" => {
                Ok(Trigger::CharactersUseHatefulOrDiscriminatoryLanguage)
            }
            "CharactersWearBlackface" => Ok(Trigger::CharactersWearBlackface),
            "QueerCharacterOutedWithoutConsent" => {
                Ok(Trigger::QueerCharacterOutedWithoutConsent)
            }
            "SignificantAgeDifferenceExistsInRelationship" => {
                Ok(Trigger::SignificantAgeDifferenceExistsInRelationship)
            }
            "DemonsOrDepictionsOfHellAppear" => Ok(Trigger::DemonsOrDepictionsOfHellAppear),
            "CharactersDiscussReligion" => Ok(Trigger::CharactersDiscussReligion),
            "ReligiousRitualsOrCeremoniesDepicted" => {
                Ok(Trigger::ReligiousRitualsOrCeremoniesDepicted)
            }
            "CharacterConvertedOrPressuredIntoReligion" => {
                Ok(Trigger::CharacterConvertedOrPressuredIntoReligion)
            }
            "ReligiousSymbolsOrArtifactsDepictedNegatively" => {
                Ok(Trigger::ReligiousSymbolsOrArtifactsDepictedNegatively)
            }
            "ContentContainsSexuallySuggestiveOrExplicitMaterial" => {
                Ok(Trigger::ContentContainsSexuallySuggestiveOrExplicitMaterial)
            }
            "CharacterExperiencesFirstSexualIntercourse" => {
                Ok(Trigger::CharacterExperiencesFirstSexualIntercourse)
            }
            "ContentFeaturesBDSM" => Ok(Trigger::ContentFeaturesBDSM),
            "CharactersEngageInIncestuousRelationships" => {
                Ok(Trigger::CharactersEngageInIncestuousRelationships)
            }
            "CharactersAppearNude" => Ok(Trigger::CharactersAppearNude),
            "ContentPortraysCharacterAsObjectOfSexualDesire" => {
                Ok(Trigger::ContentPortraysCharacterAsObjectOfSexualDesire)
            }
            "ContentFeaturesSexualActivityBetweenHumanAndAnimal" => {
                Ok(Trigger::Beastality)
            }
            "CharacterEngagesInProstitutionOrSexWork" => {
                Ok(Trigger::CharacterEngagesInProstitutionOrSexWork)
            }
            "InstancesOfSexualHarassmentNonAssault" => {
                Ok(Trigger::InstancesOfSexualHarassmentNonAssault)
            }
            "DepictionOfNonConsensualSexualActivityImplied" => {
                Ok(Trigger::DepictionOfNonConsensualSexualActivityImplied)
            }
            "SexualReferencesOrInnuendosMade" => Ok(Trigger::SexualReferencesOrInnuendosMade),
            "CharactersRidiculeMaleCharacterForCrying" => {
                Ok(Trigger::CharactersRidiculeMaleCharacterForCrying)
            }
            "CharacterExperiencesStroke" => Ok(Trigger::CharacterExperiencesStroke),
            "CharacterLivesWithChronicIllness" => Ok(Trigger::CharacterLivesWithChronicIllness),
            "CharacterExperiencesDementiaOrAlzheimersDisease" => {
                Ok(Trigger::CharacterExperiencesDementiaOrAlzheimersDisease)
            }
            "CharacterSuffersFromTerminalIllness" => {
                Ok(Trigger::CharacterSuffersFromTerminalIllness)
            }
            "CharacterContagiousOrQuarantined" => Ok(Trigger::CharacterContagiousOrQuarantined),
            "DepictionsOfMedicalEmergencies" => Ok(Trigger::DepictionsOfMedicalEmergencies),
            "ContentPromotesConservativeThemes" => {
                Ok(Trigger::ContentPromotesConservativeThemes)
            }
            "CharactersDiscussOrDebateExistentialism" => {
                Ok(Trigger::CharactersDiscussOrDebateExistentialism)
            }
            "CharactersMockObesity" => Ok(Trigger::CharactersMockObesity),
            "CharacterIsExperiencingHomelessness" => {
                Ok(Trigger::CharacterIsExperiencingHomelessness)
            }
            "CharacterExperiencesWithdrawalSymptoms" => {
                Ok(Trigger::CharacterExperiencesWithdrawalSymptoms)
            }
            "DepictionsOfDrugManufacturing" => Ok(Trigger::DepictionsOfDrugManufacturing),
            "DrugDealingOrDistributionDepicted" => Ok(Trigger::DrugDealingOrDistributionDepicted),
            "DrugParaphernaliaShown" => Ok(Trigger::DrugParaphernaliaShown),
            "CharacterEncouragesAnotherToUseDrugs" => {
                Ok(Trigger::CharacterEncouragesAnotherToUseDrugs)
            }
            "CharactersRevealTruthAboutSantaClaus" => {
                Ok(Trigger::CharactersRevealTruthAboutSantaClaus)
            }
            "AdditionalScenesAppearAfterMainCredits" => {
                Ok(Trigger::AdditionalScenesAppearAfterMainCredits)
            }
            "StoryConcludesWithUnhappyEnding" => {
                Ok(Trigger::StoryConcludesWithUnhappyEnding)
            }
            "StoryFeaturesMajorPlotTwist" => Ok(Trigger::StoryFeaturesMajorPlotTwist),
            "StoryContainsAmbiguousEnding" => Ok(Trigger::StoryContainsAmbiguousEnding),
            "UnreliableNarratorsAppear" => Ok(Trigger::UnreliableNarratorsAppear),
            "StoryContainsTimeTravelOrAlternateRealities" => {
                Ok(Trigger::StoryContainsTimeTravelOrAlternateRealities)
            }
            "CarHitsCharacter" => Ok(Trigger::CarHitsCharacter),
            "TransportationVehicleCrash" => Ok(Trigger::TransportationVehicleCrash),
            "CarHonksOrTiresScreech" => Ok(Trigger::CarHonksOrTiresScreech),
            "DepictionsOfLargeScaleNaturalDisasters" => {
                Ok(Trigger::DepictionsOfLargeScaleNaturalDisasters)
            }
            "CharacterIntentionallyUsesVehicleAsWeapon" => {
                Ok(Trigger::CharacterIntentionallyUsesVehicleAsWeapon)
            }
            "CharacterTrappedInVehicle" => Ok(Trigger::CharacterTrappedInVehicle),
            "NuclearExplosionOccurs" => Ok(Trigger::NuclearExplosionOccurs),
            "CharacterDrowns" => Ok(Trigger::CharacterDrowns),
            "BloodOrGoreAppears" => Ok(Trigger::BloodOrGoreAppears),
            "GunViolenceOccurs" => Ok(Trigger::GunViolenceOccurs),
            "UnarmedCombatOrHandToHandFightingOccur" => {
                Ok(Trigger::UnarmedCombatOrHandToHandFightingOccur)
            }
            "DepictionOfMassViolenceOrRiot" => Ok(Trigger::DepictionOfMassViolenceOrRiot),
            "RomanticBreakupOrDivorceDepicted" => {
                Ok(Trigger::RomanticBreakupOrDivorceDepicted)
            }
            "ArgumentsOrConflictsWithinFamily" => Ok(Trigger::ArgumentsOrConflictsWithinFamily),
            "AdoptionOrFosterCareDepicted" => Ok(Trigger::AdoptionOrFosterCareDepicted),
            "CharacterDisownedByFamily" => Ok(Trigger::CharacterDisownedByFamily),
            "StrainedOrHostileRelationshipsDepicted" => {
                Ok(Trigger::StrainedOrHostileRelationshipsDepicted)
            }
            "CharactersExperienceUnrequitedLove" => {
                Ok(Trigger::CharactersExperienceUnrequitedLove)
            }
            "CharacterExperiencesFlashbackRelatedToTrauma" => {
                Ok(Trigger::CharacterExperiencesFlashbackRelatedToTrauma)
            }
            "CharacterExpressSymptomsOfPtsd" => Ok(Trigger::CharacterExpressSymptomsOfPtsd),
            "DepictionOfCharacterGrievingLoss" => {
                Ok(Trigger::DepictionOfCharacterGrievingLoss)
            }
            "MagicalAbilitiesOrSpellsAppear" => Ok(Trigger::MagicalAbilitiesOrSpellsAppear),
            "MythologicalCreaturesAppear" => Ok(Trigger::MythologicalCreaturesAppear),
            "InstancesOfUnexplainedPhenomena" => Ok(Trigger::InstancesOfUnexplainedPhenomena),
            "DisturbingMedicalProceduresDepicted" => {
                Ok(Trigger::DisturbingMedicalProceduresDepicted)
            }
            "DepictionsOfExtremeHygieneIssues" => {
                Ok(Trigger::DepictionsOfExtremeHygieneIssues)
            }
            _ => Err(()), // Return an error for unknown strings
        }
    }
}

pub fn to_string_array() -> Vec<String> {
    vec![
        String::from("PersonLeavesWithoutCommunication"),
        String::from("PersonAbductsAnimal"),
        String::from("ParentalFigureAbandonsChild"),
        String::from("CharacterExpressesFeelingsOfAbandonment"),
        String::from("AbusedCharacterForgivesAbuser"),
        String::from("CharacterManipulatesPerceptionOfReality"),
        String::from("CharacterManipulatesUsingGuiltOrEmotionalBlackmail"),
        String::from("AbusedCharacterBecomesAbuser"),
        String::from("CharacterPersistentlyHarasses"),
        String::from("CharacterHarmsChild"),
        String::from("CharacterEngagesInDomesticViolence"),
        String::from("CharacterBrutalizesWomanForPublicDisplay"),
        String::from("CharacterAbusesWithBelt"),
        String::from("ParentalFiguresExhibitAbusiveBehaviorToChild"),
        String::from("CharacterExhibitsCompulsiveSubstanceEngagement"),
        String::from("CharacterObsessesOverDrugConsumption"),
        String::from("CharacterUsesIllicitDrugs"),
        String::from("AnimalDies"),
        String::from("CharactersAbuseAnimals"),
        String::from("AnimalIsHarmed"),
        String::from("CharactersEngageAnimalsInOrganizedFights"),
        String::from("DeceasedAnimalAppears"),
        String::from("PetAnimalDies"),
        String::from("ConventionallyScaryAnimalsAppear"),
        String::from("ConventionallyIckyAnimalsAppear"),
        String::from("CharactersRestrictMovement"),
        String::from("CharacterIsVictimOfPastSexualAssault"),
        String::from("CharacterSexuallyAssaultsAnother"),
        String::from("CharacterHoldsAnotherUnderwater"),
        String::from("MaleCharacterSlapsWoman"),
        String::from("CharacterEngagesInSexualActivityWithChild"),
        String::from("CharacterAdministersDrugsWithoutConsent"),
        String::from("CharactersMakeJokesAboutAssault"),
        String::from("BullyPhysicallyAssaultsAnother"),
        String::from("CharacterCoversMouth"),
        String::from("CharactersMentionRape"),
        String::from("CharacterThreatensAnotherWithHarm"),
        String::from("CharacterAttemptToPhysicallyAssaultButFail"),
        String::from("CharacterThreatensAnotherWithWeapon"),
        String::from("CharacterVerballyAssaultedOrThreatened"),
        String::from("CharacterDiesFromBeingCrushed"),
        String::from("CharacterExperiencesGenitalTraumaOrMutilation"),
        String::from("CharactersHeadGetsSquashed"),
        String::from("CharacterBurnsToDeath"),
        String::from("CharacterExperiencesMutilationToFingersOrToes"),
        String::from("CharacterGetsBuriedAlive"),
        String::from("CharacterGetsStabbed"),
        String::from("CharacterGetsChoked"),
        String::from("CharactersConsumeHumanFlesh"),
        String::from("CharactersBodyUndergoesGrotesqueTransformationOrInjury"),
        String::from("CharacterExperiencesMutilationToEyes"),
        String::from("("),
        String::from("CharactersExperienceBoneDislocations"),
        String::from("GraphicAndExcessiveDepictionOfBloodAndInjuryAppears"),
        String::from("CharacterExperiencesMutilationToThroat"),
        String::from("CharactersHandsDamaged"),
        String::from("CharacterDiesFromAsphyxiation"),
        String::from("CharacterStrugglesToBreathe"),
        String::from("CharacterLosesConsciousness"),
        String::from("CharacterBreaksBone"),
        String::from("CharactersInflictSeverePainOrSuffering"),
        String::from("CharacterExperiencesDecapitation"),
        String::from("CharacterExperiencesAmputation"),
        String::from("CharactersTeethDamaged"),
        String::from("CharacterFallsDownStairs"),
        String::from("CharacterFallsToTheirDeath"),
        String::from("CharacterSustainsAchillesTendonInjury"),
        String::from("CharacterEngagesInSelfHarmThroughShavingOrCutting"),
        String::from("CharacterExperiencesSeizure"),
        String::from("CharacterDiesByHanging"),
        String::from("CharacterGoesIntoShock"),
        String::from("CharacterIsImpaled"),
        String::from("CharacterLosesLimb"),
        String::from("DepictionsOfInternalInjuries"),
        String::from("CharacterSuffersSignificantBloodLoss"),
        String::from("CharacterIsPoisoned"),
        String::from("CharacterExperiencesLossOfHearingOrSight"),
        String::from("DepictionOfMinorCharacterContainsSexualElements"),
        String::from("CharacterAbductsInfant"),
        String::from("ChildCharacterDies"),
        String::from("BedbugsAppear"),
        String::from("CharacterVoluntarilySacrificesLife"),
        String::from("CharacterDies"),
        String::from("NonHumanCharacterDies"),
        String::from("ChildCharacterExhibitsDistressOrFear"),
        String::from("ChildCharacterSeparatedFromCaregiver"),
        String::from("ChildCharacterPutInDangerousSituation"),
        String::from("ChildrenDepictedInUnsafeOrNeglectfulEnvironments"),
        String::from("CharactersUseRSlur"),
        String::from("CharacterExperiencesDrugOverdose"),
        String::from("CharactersExhibitAgeism"),
        String::from("CharactersExhibitClassism"),
        String::from("CharactersExhibitAbleism"),
        String::from("DiscriminationBasedOnNationalityOrOrigin"),
        String::from("DepictionsOfSystemicDiscrimination"),
        String::from("ParentalFigureDies"),
        String::from("CharacterEngagesInInfidelity"),
        String::from("CharacterDestroysChildsToy"),
        String::from("FamilyMemberCharacterDies"),
        String::from("CharacterAbductsAnother"),
        String::from("ContentDepictingIrregularClustersOfHolesAppears"),
        String::from("MannequinCharactersAppear"),
        String::from("SharpObjectsFeatured"),
        String::from("ClownPassingCharactersAppear"),
        String::from("CharacterBecomesPossessed"),
        String::from("CharacterAppearsInShowerScene"),
        String::from("GhostCharactersAppear"),
        String::from("SuddenAndUnexpectedFrightsOccur"),
        String::from("CreepyOrUnsettlingSoundsOccur"),
        String::from("PsychologicalHorrorElementsAppear"),
        String::from("DisturbingOrUnsettlingVisualsAppear"),
        String::from("CharacterStalkedOrPursued"),
        String::from("CharacterWetsOrSoilsThemselves"),
        String::from("CharacterFarts"),
        String::from("CharacterConsumesAnotherCharacter"),
        String::from("CharacterVomits"),
        String::from("CharacterDefecatesOnScreen"),
        String::from("CharacterSpits"),
        String::from("DepictionsOfSeptember11thAttacksAppear"),
        String::from("ContentGlorifiesOrPromotesLawEnforcement"),
        String::from("CharacterExperiencesIncarceration"),
        String::from("PoliceBrutalityDepicted"),
        String::from("FalseArrestsOrUnjustIncarcerationsDepicted"),
        String::from("BisexualCharacterEngagesInInfidelity"),
        String::from("TransPersonCharacterReceivesPredatoryDepiction"),
        String::from("CharactersReferToTransPersonByPreviousName"),
        String::from(
            "CharactersRevealLgbtPersonCharacterSexualOrientationOrGenderIdentityWithoutConsent",
        ),
        String::from("CharactersUseIncorrectGenderPronounsOrTerms"),
        String::from("CharactersUseHomophobicSlurs"),
        String::from("LgbtPersonCharacterDies"),
        String::from("CharactersUseHatefulOrDiscriminatoryLanguage"),
        String::from("CharactersWearBlackface"),
        String::from("QueerCharacterOutedWithoutConsent"),
        String::from("SignificantAgeDifferenceExistsInRelationship"),
        String::from("DemonsOrDepictionsOfHellAppear"),
        String::from("CharactersDiscussReligion"),
        String::from("ReligiousRitualsOrCeremoniesDepicted"),
        String::from("CharacterConvertedOrPressuredIntoReligion"),
        String::from("ReligiousSymbolsOrArtifactsDepictedNegatively"),
        String::from("ContentContainsSexuallySuggestiveOrExplicitMaterial"),
        String::from("CharacterExperiencesFirstSexualIntercourse"),
        String::from("ContentFeaturesBDSM"),
        String::from("CharactersEngageInIncestuousRelationships"),
        String::from("CharactersAppearNude"),
        String::from("ContentPortraysCharacterAsObjectOfSexualDesire"),
        String::from("ContentFeaturesSexualActivityBetweenHumanAndAnimal"),
        String::from("CharacterEngagesInProstitutionOrSexWork"),
        String::from("InstancesOfSexualHarassmentNonAssault"),
        String::from("DepictionOfNonConsensualSexualActivityImplied"),
        String::from("SexualReferencesOrInnuendosMade"),
        String::from("CharactersRidiculeMaleCharacterForCrying"),
        String::from("CharacterExperiencesStroke"),
        String::from("CharacterLivesWithChronicIllness"),
        String::from("CharacterExperiencesDementiaOrAlzheimersDisease"),
        String::from("CharacterSuffersFromTerminalIllness"),
        String::from("CharacterContagiousOrQuarantined"),
        String::from("DepictionsOfMedicalEmergencies"),
        String::from("ContentPromotesConservativeThemes"),
        String::from("CharactersDiscussOrDebateExistentialism"),
        String::from("CharactersMockObesity"),
        String::from("CharacterIsExperiencingHomelessness"),
        String::from("CharacterExperiencesWithdrawalSymptoms"),
        String::from("DepictionsOfDrugManufacturing"),
        String::from("DrugDealingOrDistributionDepicted"),
        String::from("DrugParaphernaliaShown"),
        String::from("CharacterEncouragesAnotherToUseDrugs"),
        String::from("CharactersRevealTruthAboutSantaClaus"),
        String::from("AdditionalScenesAppearAfterMainCredits"),
        String::from("StoryConcludesWithUnhappyEnding"),
        String::from("StoryFeaturesMajorPlotTwist"),
        String::from("StoryContainsAmbiguousEnding"),
        String::from("UnreliableNarratorsAppear"),
        String::from("StoryContainsTimeTravelOrAlternateRealities"),
        String::from("CarHitsCharacter"),
        String::from("TransportationVehicleCrash"),
        String::from("CarHonksOrTiresScreech"),
        String::from("DepictionsOfLargeScaleNaturalDisasters"),
        String::from("CharacterIntentionallyUsesVehicleAsWeapon"),
        String::from("CharacterTrappedInVehicle"),
        String::from("NuclearExplosionOccurs"),
        String::from("CharacterDrowns"),
        String::from("BloodOrGoreAppears"),
        String::from("GunViolenceOccurs"),
        String::from("UnarmedCombatOrHandToHandFightingOccur"),
        String::from("DepictionOfMassViolenceOrRiot"),
        String::from("RomanticBreakupOrDivorceDepicted"),
        String::from("ArgumentsOrConflictsWithinFamily"),
        String::from("AdoptionOrFosterCareDepicted"),
        String::from("CharacterDisownedByFamily"),
        String::from("StrainedOrHostileRelationshipsDepicted"),
        String::from("CharactersExperienceUnrequitedLove"),
        String::from("CharacterExperiencesFlashbackRelatedToTrauma"),
        String::from("CharacterExpressSymptomsOfPtsd"),
        String::from("IsThereADepictionOfCharacterGrievingALoss"),
        String::from("MagicalAbilitiesOrSpellsAppear"),
        String::from("MythologicalCreaturesAppear"),
        String::from("InstancesOfUnexplainedPhenomena"),
        String::from("DisturbingMedicalProceduresDepicted"),
        String::from("DepictionsOfExtremeHygieneIssues"),
    ]
}

pub fn get_all_questions() -> Vec<String> {
    to_string_array()
        .iter()
        .filter_map(|s| Trigger::from_str(s).ok())
        .map(|variant| variant.to_question().content.to_string())
        .collect()
}
