//! Canonical IRIs, prefixes, and OWL/RDFS/SKOS/PROV `TBox` vocabulary for `FOO-Spec`.

use foo_core::SCHEMA_VERSION;
use oxigraph::model::{Literal, NamedNode, NamedOrBlankNode, Term, Triple};

/// Ontology term namespace URI (`foo:`).
pub const FOO_NS: &str = "https://forest-of-origins.github.io/forest-of-origins/ontology#";

/// Canonical ontology document IRI.
pub const FOO_ONTOLOGY_IRI: &str = "https://forest-of-origins.github.io/forest-of-origins/ontology";

/// Canonical instance resource namespace URI (`foor:`).
pub const FOO_RES_NS: &str = "https://forest-of-origins.github.io/forest-of-origins/resource/";

pub const RDF_NS: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#";
pub const RDFS_NS: &str = "http://www.w3.org/2000/01/rdf-schema#";
pub const OWL_NS: &str = "http://www.w3.org/2002/07/owl#";
pub const SKOS_NS: &str = "http://www.w3.org/2004/02/skos/core#";
pub const DCTERMS_NS: &str = "http://purl.org/dc/terms/";
pub const PROV_NS: &str = "http://www.w3.org/ns/prov#";
pub const XSD_NS: &str = "http://www.w3.org/2001/XMLSchema#";
pub const WD_NS: &str = "http://www.wikidata.org/entity/";

/// Standard prefix declarations registered for `Turtle` serialization and `SPARQL` evaluation.
pub const STANDARD_PREFIXES: &[(&str, &str)] = &[
    ("foo", FOO_NS),
    ("foor", FOO_RES_NS),
    ("rdf", RDF_NS),
    ("rdfs", RDFS_NS),
    ("owl", OWL_NS),
    ("skos", SKOS_NS),
    ("dcterms", DCTERMS_NS),
    ("prov", PROV_NS),
    ("xsd", XSD_NS),
    ("wd", WD_NS),
];

const CC_BY_4_0: &str = "https://creativecommons.org/licenses/by/4.0/";
const REPO_URL: &str = "https://github.com/forest-of-origins/forest-of-origins";

/// Builds a `NamedNode` under the given namespace URI.
pub(crate) fn ns_node(ns: &str, local: &str) -> NamedNode {
    NamedNode::new_unchecked(format!("{ns}{local}"))
}

/// Builds a `NamedNode` in the `foo:` ontology namespace.
pub(crate) fn foo_term(local: &str) -> NamedNode {
    ns_node(FOO_NS, local)
}

/// Builds a `NamedNode` in the `foor:` resource namespace with percent-encoding
/// for characters outside `[A-Za-z0-9._:-]`.
///
/// All canonical IDs (`FOO-CL-000001`, `FOO-RT-000001`, `SUB:BAR.CARBON`,
/// `ENV:STD_BARYON_3D`) remain unencoded, deterministic, valid `Turtle` local names.
pub(crate) fn resource_node(raw_id: &str) -> NamedNode {
    let mut encoded = String::with_capacity(FOO_RES_NS.len() + raw_id.len());
    encoded.push_str(FOO_RES_NS);
    for byte in raw_id.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b':' | b'-') {
            encoded.push(char::from(byte));
        } else {
            use std::fmt::Write;
            let _ = write!(&mut encoded, "%{byte:02X}");
        }
    }
    NamedNode::new_unchecked(encoded)
}

/// Deterministic sub-resource IRI for an entity's `EpistemicProfile`.
pub(crate) fn epistemic_node(owner_id: &str) -> NamedNode {
    resource_node(&format!("{owner_id}-epistemic"))
}

/// Deterministic sub-resource IRI for an entity's `LifeCriteriaVector`.
pub(crate) fn life_criteria_node(owner_id: &str) -> NamedNode {
    resource_node(&format!("{owner_id}-life-criteria"))
}

/// Deterministic sub-resource IRI for a 1-based `CompositeComponent`.
pub(crate) fn component_node(composite_id: &str, index: usize) -> NamedNode {
    resource_node(&format!("{composite_id}-component-{index}"))
}

/// Deterministic sub-resource IRI for a 1-based `VernacularMapping`.
pub(crate) fn mapping_node(vernacular_id: &str, index: usize) -> NamedNode {
    resource_node(&format!("{vernacular_id}-mapping-{index}"))
}

pub(crate) fn triple_node(
    subject: &NamedNode,
    predicate: &NamedNode,
    object: &NamedNode,
) -> Triple {
    Triple::new(
        NamedOrBlankNode::NamedNode(subject.clone()),
        predicate.clone(),
        Term::NamedNode(object.clone()),
    )
}

pub(crate) fn triple_lit(subject: &NamedNode, predicate: &NamedNode, literal: Literal) -> Triple {
    Triple::new(
        NamedOrBlankNode::NamedNode(subject.clone()),
        predicate.clone(),
        Term::Literal(literal),
    )
}

pub(crate) fn rdf_type(subject: &NamedNode, class_node: &NamedNode) -> Triple {
    triple_node(subject, &ns_node(RDF_NS, "type"), class_node)
}

fn lang_literal(text: &str, lang: &str) -> Literal {
    Literal::new_language_tagged_literal_unchecked(text, lang)
}

fn add_labels(out: &mut Vec<Triple>, node: &NamedNode, en: &str, zh: &str, comment_en: &str) {
    let rdfs_label = ns_node(RDFS_NS, "label");
    let rdfs_comment = ns_node(RDFS_NS, "comment");
    out.push(triple_lit(node, &rdfs_label, lang_literal(en, "en")));
    out.push(triple_lit(node, &rdfs_label, lang_literal(zh, "zh-Hant")));
    out.push(triple_lit(
        node,
        &rdfs_comment,
        lang_literal(comment_en, "en"),
    ));
}

fn add_class(
    out: &mut Vec<Triple>,
    local: &str,
    en: &str,
    zh: &str,
    comment_en: &str,
    superclasses: &[NamedNode],
    wikidata: Option<&str>,
) {
    let node = foo_term(local);
    out.push(rdf_type(&node, &ns_node(OWL_NS, "Class")));
    add_labels(out, &node, en, zh, comment_en);
    let subclass_of = ns_node(RDFS_NS, "subClassOf");
    for sup in superclasses {
        out.push(triple_node(&node, &subclass_of, sup));
    }
    if let Some(qid) = wikidata {
        out.push(triple_node(
            &node,
            &ns_node(SKOS_NS, "relatedMatch"),
            &ns_node(WD_NS, qid),
        ));
    }
}

fn add_individual(
    out: &mut Vec<Triple>,
    local: &str,
    class_local: &str,
    en: &str,
    zh: &str,
    comment_en: &str,
    wikidata: Option<&str>,
) -> NamedNode {
    let node = foo_term(local);
    out.push(rdf_type(&node, &ns_node(OWL_NS, "NamedIndividual")));
    out.push(rdf_type(&node, &foo_term(class_local)));
    add_labels(out, &node, en, zh, comment_en);
    if let Some(qid) = wikidata {
        out.push(triple_node(
            &node,
            &ns_node(SKOS_NS, "relatedMatch"),
            &ns_node(WD_NS, qid),
        ));
    }
    node
}

#[allow(clippy::too_many_arguments)]
fn add_obj_prop(
    out: &mut Vec<Triple>,
    local: &str,
    en: &str,
    zh: &str,
    comment_en: &str,
    domain: Option<&NamedNode>,
    range: Option<&NamedNode>,
    super_prop: Option<&NamedNode>,
) {
    let node = foo_term(local);
    out.push(rdf_type(&node, &ns_node(OWL_NS, "ObjectProperty")));
    add_labels(out, &node, en, zh, comment_en);
    if let Some(d) = domain {
        out.push(triple_node(&node, &ns_node(RDFS_NS, "domain"), d));
    }
    if let Some(r) = range {
        out.push(triple_node(&node, &ns_node(RDFS_NS, "range"), r));
    }
    if let Some(sp) = super_prop {
        out.push(triple_node(&node, &ns_node(RDFS_NS, "subPropertyOf"), sp));
    }
}

fn add_data_prop(
    out: &mut Vec<Triple>,
    local: &str,
    en: &str,
    zh: &str,
    comment_en: &str,
    domain: Option<&NamedNode>,
    xsd_range: &str,
) {
    let node = foo_term(local);
    out.push(rdf_type(&node, &ns_node(OWL_NS, "DatatypeProperty")));
    add_labels(out, &node, en, zh, comment_en);
    if let Some(d) = domain {
        out.push(triple_node(&node, &ns_node(RDFS_NS, "domain"), d));
    }
    out.push(triple_node(
        &node,
        &ns_node(RDFS_NS, "range"),
        &ns_node(XSD_NS, xsd_range),
    ));
}

#[allow(clippy::too_many_lines)]
fn emit_classes(out: &mut Vec<Triple>) {
    let entity = foo_term("Entity");
    let skos_concept = ns_node(SKOS_NS, "Concept");
    let prov_entity = ns_node(PROV_NS, "Entity");
    let prov_influence = ns_node(PROV_NS, "Influence");

    add_class(
        out,
        "Entity",
        "FOO Entity",
        "起源之林實體",
        "Base class for L1/L2 ontological entities in FOO-Spec.",
        &[],
        None,
    );
    add_class(
        out,
        "Substrate",
        "Physical Substrate",
        "物理基底",
        "L0 orthogonal media attribute (not an ancestor).",
        std::slice::from_ref(&skos_concept),
        None,
    );
    add_class(
        out,
        "PlaneEnvironment",
        "Plane Environment",
        "位面環境參數",
        "L0 habitat/physical parameter record (not a clade).",
        std::slice::from_ref(&skos_concept),
        None,
    );
    add_class(
        out,
        "OriginRoot",
        "Origin Root",
        "獨立起源根",
        "L1 independent evolutionary origin tree root.",
        std::slice::from_ref(&entity),
        None,
    );
    add_class(
        out,
        "CladeNode",
        "Clade Node",
        "演化支節點",
        "L1 rankless PhyloCode-style nested clade node.",
        std::slice::from_ref(&entity),
        Some("Q713623"),
    );
    add_class(
        out,
        "PhylogeneticEdge",
        "Phylogenetic Edge",
        "演化關係邊",
        "Reified directed L1 edge in the phylogenetic DAG/network.",
        std::slice::from_ref(&prov_influence),
        None,
    );
    add_class(
        out,
        "CompositeEntity",
        "Composite Entity",
        "跨起源複合體",
        "L2 multi-origin assembly enforcing at least two distinct ACTIVE components.",
        std::slice::from_ref(&entity),
        None,
    );
    add_class(
        out,
        "CompositeComponent",
        "Composite Component",
        "複合體組成項",
        "Deterministic constituent record linking a CompositeEntity to a component entity.",
        &[],
        None,
    );
    add_class(
        out,
        "CausalAgent",
        "Causal Agent",
        "外源致因媒介",
        "L2 causal agent driving an AGENT_INDUCED_STATE overlay.",
        std::slice::from_ref(&entity),
        None,
    );
    add_class(
        out,
        "ConditionOverlay",
        "Condition Overlay",
        "轉化狀態疊層",
        "L2 post-somatic, plastic, or agent-induced state overlay stripped from host clades.",
        std::slice::from_ref(&entity),
        None,
    );
    add_class(
        out,
        "AppendixRecord",
        "Appendix Record",
        "非生命／非演化附錄",
        "L2 non-life phenomenon, field echo, or non-evolving artifact excluded from L1 descent.",
        std::slice::from_ref(&entity),
        None,
    );
    out.push(triple_node(
        &foo_term("AppendixRecord"),
        &ns_node(OWL_NS, "disjointWith"),
        &foo_term("CladeNode"),
    ));
    add_class(
        out,
        "EcologicalGuild",
        "Ecological Guild",
        "生態位機能標籤",
        "L3 cross-tree, non-phylogenetic functional guild tag.",
        std::slice::from_ref(&skos_concept),
        Some("Q178652"),
    );
    add_class(
        out,
        "EvidenceRecord",
        "Evidence Record",
        "文獻與觀測證據",
        "L4 historical text, folklore record, or observational evidence source.",
        std::slice::from_ref(&prov_entity),
        None,
    );
    add_class(
        out,
        "VernacularTerm",
        "Vernacular Term",
        "全球俗名條目",
        "L4 cross-cultural vernacular label mapping onto L1/L2 targets across time.",
        std::slice::from_ref(&skos_concept),
        None,
    );
    add_class(
        out,
        "VernacularMapping",
        "Vernacular Mapping",
        "俗名時期映射",
        "Deterministic era-scoped mapping from a VernacularTerm to an L1/L2 target.",
        &[],
        None,
    );
    add_class(
        out,
        "EpistemicProfile",
        "Epistemic Profile",
        "認識論狀態紀錄",
        "Epistemic ledger recording confidence, evidence, and falsifiable predictions.",
        std::slice::from_ref(&prov_entity),
        None,
    );
    add_class(
        out,
        "LifeCriteriaVector",
        "Life Criteria Vector",
        "四軸生命操作向量",
        "Operational four-axis life threshold vector (AX-06).",
        &[],
        None,
    );
}

#[allow(clippy::too_many_lines)]
fn emit_enum_individuals(out: &mut Vec<Triple>) {
    let is_backbone = foo_term("isBackboneEdge");

    add_class(
        out,
        "OriginClass",
        "Origin Class",
        "起源類別",
        "Origin category of an OriginRoot.",
        &[],
        None,
    );
    add_individual(
        out,
        "PrimaryAbiogenesis",
        "OriginClass",
        "Primary Abiogenesis",
        "原生自生起源",
        "Independent spontaneous abiogenesis or emergence.",
        None,
    );
    add_individual(
        out,
        "SecondaryEngineeredOrigin",
        "OriginClass",
        "Secondary Engineered Origin",
        "二次工程起源",
        "Autonomous evolving lineage engineered by a referenced creator.",
        None,
    );
    add_individual(
        out,
        "MemeticEmergence",
        "OriginClass",
        "Memetic Emergence",
        "模因湧現起源",
        "Distributed memetic lineage sustained by host ecologies.",
        None,
    );
    add_individual(
        out,
        "UnknownExternal",
        "OriginClass",
        "Unknown External Origin",
        "未知外源起源",
        "External origin pending broader observational bandwidth.",
        None,
    );

    add_class(
        out,
        "EdgeType",
        "Edge Type",
        "演化邊類型",
        "Relationship type for L1 PhylogeneticEdge instances.",
        &[],
        None,
    );
    for (local, en, zh, desc, backbone) in [
        (
            "VerticalDescent",
            "Vertical Descent",
            "垂直傳承",
            "Vertical phylogenetic descent within a single OriginRoot.",
            true,
        ),
        (
            "HybridOrigin",
            "Hybrid Origin",
            "雜交起源",
            "Reticulate backbone hybridization within a single OriginRoot.",
            true,
        ),
        (
            "HorizontalTransfer",
            "Horizontal Transfer",
            "水平轉移",
            "Non-backbone cross-lineage information or gene transfer (HGT).",
            false,
        ),
        (
            "MemeticBranch",
            "Memetic Branch",
            "模因分支",
            "Backbone memetic branching edge.",
            true,
        ),
        (
            "EngineeredBy",
            "Engineered By",
            "外源工程改寫",
            "Non-backbone engineering link from creator entity to engineered clade.",
            false,
        ),
    ] {
        let ind = add_individual(out, local, "EdgeType", en, zh, desc, None);
        out.push(triple_lit(
            &ind,
            &is_backbone,
            Literal::new_typed_literal(
                if backbone { "true" } else { "false" },
                ns_node(XSD_NS, "boolean"),
            ),
        ));
    }

    add_class(
        out,
        "CompositeKind",
        "Composite Kind",
        "複合體類型",
        "Assembly category for an L2 CompositeEntity.",
        &[],
        None,
    );
    add_individual(
        out,
        "SymbiontHolobiont",
        "CompositeKind",
        "Symbiont Holobiont",
        "共生體／全生物體",
        "Persistent symbiotic holobiont assembly.",
        None,
    );
    add_individual(
        out,
        "Chimera",
        "CompositeKind",
        "Chimera",
        "嵌合體",
        "Chimerized multi-lineage organism.",
        None,
    );
    add_individual(
        out,
        "EmbodiedVessel",
        "CompositeKind",
        "Embodied Vessel",
        "載體棲宿",
        "Autonomous lineage embodied inside an inorganic or distinct vessel.",
        None,
    );

    add_class(
        out,
        "ComponentStatus",
        "Component Status",
        "組成項狀態",
        "Lifecycle status of a CompositeComponent.",
        &[],
        None,
    );
    add_individual(
        out,
        "ComponentActive",
        "ComponentStatus",
        "Active",
        "啟用",
        "Active component required by INV-COMPOSITE-MIN-TWO.",
        None,
    );
    add_individual(
        out,
        "ComponentDormant",
        "ComponentStatus",
        "Dormant",
        "休眠",
        "Dormant component.",
        None,
    );
    add_individual(
        out,
        "ComponentDeprecated",
        "ComponentStatus",
        "Deprecated",
        "已棄用",
        "Deprecated component.",
        None,
    );

    add_class(
        out,
        "ConditionType",
        "Condition Type",
        "轉化狀態類型",
        "State overlay variant for an L2 ConditionOverlay.",
        &[],
        None,
    );
    add_individual(
        out,
        "AgentInducedState",
        "ConditionType",
        "Agent-Induced State",
        "外源媒介誘導態",
        "State induced by a referenced CausalAgent.",
        None,
    );
    add_individual(
        out,
        "PostSomaticMorph",
        "ConditionType",
        "Post-Somatic Morph",
        "死後載體遷移態",
        "Post-somatic morph retaining adaptive feedback on eligible hosts.",
        None,
    );
    add_individual(
        out,
        "PhenotypicPlasticity",
        "ConditionType",
        "Phenotypic Plasticity",
        "表型可塑性",
        "Reversible or triggered morphotype expressed by eligible hosts.",
        None,
    );

    add_class(
        out,
        "AppendixCategory",
        "Appendix Category",
        "附錄分類",
        "Non-life or non-evolving appendix category (AX-06).",
        &[],
        None,
    );
    add_individual(
        out,
        "AbioticPhenomenon",
        "AppendixCategory",
        "Abiotic Phenomenon",
        "純物理現象",
        "Personified abiotic physical phenomenon.",
        None,
    );
    add_individual(
        out,
        "FieldEcho",
        "AppendixCategory",
        "Field Echo",
        "非自主場域殘響",
        "Non-adaptive environmental recording or echo.",
        None,
    );
    add_individual(
        out,
        "StaticArtifactOrAutomaton",
        "AppendixCategory",
        "Static Artifact or Automaton",
        "靜態造物／自動機",
        "Artifact lacking the first three life criteria.",
        None,
    );
    add_individual(
        out,
        "AutonomousSingletonArtifact",
        "AppendixCategory",
        "Autonomous Singleton Artifact",
        "自主單體造物",
        "Autonomous artifact lacking descent with modification.",
        None,
    );

    add_class(
        out,
        "EpistemicStatus",
        "Epistemic Status",
        "認識論狀態",
        "Epistemic confidence and testability classification.",
        &[],
        None,
    );
    add_individual(
        out,
        "EpistemicResolved",
        "EpistemicStatus",
        "Resolved",
        "已解析",
        "High-confidence resolved entry.",
        None,
    );
    add_individual(
        out,
        "EpistemicPartiallyMapped",
        "EpistemicStatus",
        "Partially Mapped",
        "部分映射",
        "Partially mapped entry with open details.",
        None,
    );
    add_individual(
        out,
        "EpistemicHypothetical",
        "EpistemicStatus",
        "Hypothetical",
        "假說階段",
        "Hypothetical model requiring falsifiable predictions.",
        None,
    );
    add_individual(
        out,
        "EpistemicIncertaeSedis",
        "EpistemicStatus",
        "Incertae Sedis",
        "分類地位未定",
        "Observational bandwidth gap requiring falsifiable predictions (AX-08).",
        None,
    );
    add_individual(
        out,
        "EpistemicSynonymDeprecated",
        "EpistemicStatus",
        "Synonym Deprecated",
        "同義廢棄",
        "Deprecated synonym entry.",
        None,
    );

    add_class(
        out,
        "PhylogeneticGrade",
        "Phylogenetic Grade",
        "支序等級",
        "Computed phylogenetic grade derived strictly by foo-graph.",
        &[],
        None,
    );
    add_individual(
        out,
        "Monophyletic",
        "PhylogeneticGrade",
        "Monophyletic",
        "單系群",
        "Includes MRCA clade(s) and all descendants.",
        Some("Q210958"),
    );
    add_individual(
        out,
        "Paraphyletic",
        "PhylogeneticGrade",
        "Paraphyletic",
        "並系群",
        "Single root/MRCA set omitting some descendant clades.",
        Some("Q208755"),
    );
    add_individual(
        out,
        "Polyphyletic",
        "PhylogeneticGrade",
        "Polyphyletic",
        "多系群",
        "Spans multiple independent origins or excludes its common ancestor.",
        Some("Q217743"),
    );
    add_individual(
        out,
        "NonPhylogenetic",
        "PhylogeneticGrade",
        "Non-Phylogenetic",
        "非親緣群",
        "Maps exclusively to L2 overlays/appendices without L1 clades.",
        None,
    );
}

#[allow(clippy::too_many_lines)]
fn emit_object_properties(out: &mut Vec<Triple>) {
    let entity = foo_term("Entity");
    let root = foo_term("OriginRoot");
    let clade = foo_term("CladeNode");
    let edge = foo_term("PhylogeneticEdge");
    let composite = foo_term("CompositeEntity");
    let component = foo_term("CompositeComponent");
    let agent = foo_term("CausalAgent");
    let condition = foo_term("ConditionOverlay");
    let appendix = foo_term("AppendixRecord");
    let guild = foo_term("EcologicalGuild");
    let evidence = foo_term("EvidenceRecord");
    let vernacular = foo_term("VernacularTerm");
    let mapping = foo_term("VernacularMapping");
    let epistemic = foo_term("EpistemicProfile");
    let life_criteria = foo_term("LifeCriteriaVector");
    let prov_attributed = ns_node(PROV_NS, "wasAttributedTo");
    let prov_derived = ns_node(PROV_NS, "wasDerivedFrom");

    add_obj_prop(
        out,
        "hasSubstrate",
        "has substrate",
        "具物理基底",
        "Links an entity to its orthogonal L0 physical substrate.",
        Some(&entity),
        Some(&foo_term("Substrate")),
        None,
    );
    add_obj_prop(
        out,
        "hasEnvironment",
        "has environment",
        "棲息位面環境",
        "Links an entity to its L0 plane environment parameter.",
        Some(&entity),
        Some(&foo_term("PlaneEnvironment")),
        None,
    );
    add_obj_prop(
        out,
        "hasOriginClass",
        "has origin class",
        "具起源類別",
        "Origin classification of an OriginRoot.",
        Some(&root),
        Some(&foo_term("OriginClass")),
        None,
    );
    add_obj_prop(
        out,
        "createdBy",
        "created by",
        "創造者",
        "Creator entity referenced by SecondaryEngineeredOrigin.",
        Some(&root),
        Some(&entity),
        Some(&prov_attributed),
    );
    add_obj_prop(
        out,
        "hostEcology",
        "host ecology",
        "宿主生態支",
        "Host clade sustaining a memetic or dependent OriginRoot.",
        Some(&root),
        Some(&clade),
        None,
    );
    add_obj_prop(
        out,
        "inRoot",
        "in root",
        "隸屬起源根",
        "Independent OriginRoot containing a CladeNode.",
        Some(&clade),
        Some(&root),
        None,
    );
    add_obj_prop(
        out,
        "exhibitsGuild",
        "exhibits guild",
        "具生態位標籤",
        "Attaches an L3 cross-tree EcologicalGuild tag.",
        Some(&entity),
        Some(&guild),
        None,
    );
    add_obj_prop(
        out,
        "hasEpistemicProfile",
        "has epistemic profile",
        "具認識論紀錄",
        "Attaches an EpistemicProfile to an entity or PhylogeneticEdge.",
        None,
        Some(&epistemic),
        None,
    );
    add_obj_prop(
        out,
        "hasLifeCriteria",
        "has life criteria",
        "具生命操作向量",
        "Attaches a four-axis LifeCriteriaVector to a CladeNode or AppendixRecord.",
        Some(&entity),
        Some(&life_criteria),
        None,
    );
    add_obj_prop(
        out,
        "edgeSource",
        "edge source",
        "演化邊起點",
        "Source node of a reified PhylogeneticEdge.",
        Some(&edge),
        Some(&entity),
        None,
    );
    add_obj_prop(
        out,
        "edgeTarget",
        "edge target",
        "演化邊終點",
        "Target CladeNode of a reified PhylogeneticEdge (INV-NO-ABIOTIC-IN-CLADE).",
        Some(&edge),
        Some(&clade),
        None,
    );
    add_obj_prop(
        out,
        "hasEdgeType",
        "has edge type",
        "具演化邊類型",
        "Classifies a PhylogeneticEdge as vertical, hybrid, HGT, memetic, or engineered.",
        Some(&edge),
        Some(&foo_term("EdgeType")),
        None,
    );
    add_obj_prop(
        out,
        "backboneParent",
        "backbone parent",
        "骨幹親代",
        "Direct backbone inheritance shortcut enabling SPARQL foo:backboneParent+ traversal.",
        Some(&clade),
        Some(&entity),
        None,
    );
    add_obj_prop(
        out,
        "reticulateSource",
        "reticulate source",
        "網狀外源來源",
        "Direct non-backbone HGT/engineering shortcut enabling SPARQL reticulate traversal.",
        Some(&clade),
        Some(&entity),
        None,
    );
    add_obj_prop(
        out,
        "hasCompositeKind",
        "has composite kind",
        "具複合體類型",
        "Classification of an L2 CompositeEntity.",
        Some(&composite),
        Some(&foo_term("CompositeKind")),
        None,
    );
    add_obj_prop(
        out,
        "hasComponent",
        "has component",
        "含組成項",
        "Links a CompositeEntity to a deterministic CompositeComponent node.",
        Some(&composite),
        Some(&component),
        None,
    );
    add_obj_prop(
        out,
        "componentEntity",
        "component entity",
        "組成實體",
        "Entity referenced by a CompositeComponent.",
        Some(&component),
        Some(&entity),
        None,
    );
    add_obj_prop(
        out,
        "componentStatus",
        "component status",
        "組成狀態",
        "Lifecycle status of a CompositeComponent.",
        Some(&component),
        Some(&foo_term("ComponentStatus")),
        None,
    );
    add_obj_prop(
        out,
        "originClade",
        "origin clade",
        "起源演化支",
        "Optional CladeNode origin of a CausalAgent.",
        Some(&agent),
        Some(&clade),
        None,
    );
    add_obj_prop(
        out,
        "hasConditionType",
        "has condition type",
        "具轉化狀態類型",
        "Variant classification of a ConditionOverlay.",
        Some(&condition),
        Some(&foo_term("ConditionType")),
        None,
    );
    add_obj_prop(
        out,
        "causalAgent",
        "causal agent",
        "致因媒介",
        "CausalAgent driving an AGENT_INDUCED_STATE ConditionOverlay.",
        Some(&condition),
        Some(&agent),
        None,
    );
    add_obj_prop(
        out,
        "eligibleHost",
        "eligible host",
        "相容宿主支",
        "Eligible host CladeNode for a ConditionOverlay (INV-POST-SOMATIC-HOST).",
        Some(&condition),
        Some(&clade),
        None,
    );
    add_obj_prop(
        out,
        "hasAppendixCategory",
        "has appendix category",
        "具附錄分類",
        "Category of a non-evolving or abiotic AppendixRecord.",
        Some(&appendix),
        Some(&foo_term("AppendixCategory")),
        None,
    );
    add_obj_prop(
        out,
        "derivedFromClade",
        "derived from clade",
        "衍生自演化支",
        "Optional source CladeNode from which an AppendixRecord was derived.",
        Some(&appendix),
        Some(&clade),
        Some(&prov_derived),
    );
    add_obj_prop(
        out,
        "hasEpistemicStatus",
        "has epistemic status",
        "具認識論狀態",
        "Status enum individual for an EpistemicProfile.",
        Some(&epistemic),
        Some(&foo_term("EpistemicStatus")),
        None,
    );
    add_obj_prop(
        out,
        "supportedBy",
        "supported by",
        "證據支持",
        "Links an EpistemicProfile or VernacularMapping to a supporting EvidenceRecord.",
        None,
        Some(&evidence),
        Some(&prov_derived),
    );
    add_obj_prop(
        out,
        "computedPhylogeneticGrade",
        "computed phylogenetic grade",
        "計算支序等級",
        "Read-only phylogenetic grade computed by foo-graph.",
        Some(&vernacular),
        Some(&foo_term("PhylogeneticGrade")),
        None,
    );
    add_obj_prop(
        out,
        "mrcaClade",
        "MRCA clade",
        "最近共同祖先支",
        "Computed minimal common ancestor CladeNode for a VernacularTerm.",
        Some(&vernacular),
        Some(&clade),
        None,
    );
    add_obj_prop(
        out,
        "hasMapping",
        "has mapping",
        "具時期映射",
        "Links a VernacularTerm to a deterministic era-scoped VernacularMapping.",
        Some(&vernacular),
        Some(&mapping),
        None,
    );
    add_obj_prop(
        out,
        "mapsTo",
        "maps to",
        "映射至",
        "Target L1/L2 entity referenced by a VernacularMapping.",
        Some(&mapping),
        Some(&entity),
        None,
    );
}

#[allow(clippy::too_many_lines)]
fn emit_datatype_properties(out: &mut Vec<Triple>) {
    let edge = foo_term("PhylogeneticEdge");
    let component = foo_term("CompositeComponent");
    let agent = foo_term("CausalAgent");
    let condition = foo_term("ConditionOverlay");
    let evidence = foo_term("EvidenceRecord");
    let vernacular = foo_term("VernacularTerm");
    let mapping = foo_term("VernacularMapping");
    let epistemic = foo_term("EpistemicProfile");
    let life_criteria = foo_term("LifeCriteriaVector");

    add_data_prop(
        out,
        "code",
        "code",
        "受控代碼",
        "Controlled vocabulary code (e.g., SUB:BAR.CARBON).",
        None,
        "string",
    );
    add_data_prop(
        out,
        "example",
        "example",
        "典型案例",
        "Illustrative example for an L0 Substrate.",
        Some(&foo_term("Substrate")),
        "string",
    );
    add_data_prop(
        out,
        "isBackboneEdge",
        "is backbone edge",
        "是否骨幹邊",
        "True for VerticalDescent, HybridOrigin, and MemeticBranch edge types.",
        Some(&foo_term("EdgeType")),
        "boolean",
    );
    add_data_prop(
        out,
        "edgeWeight",
        "edge weight",
        "邊權重",
        "Optional quantitative weight on a PhylogeneticEdge.",
        Some(&edge),
        "double",
    );
    add_data_prop(
        out,
        "confidence",
        "confidence",
        "信心值",
        "Confidence score in [0, 1] for epistemic profiles or vernacular mappings.",
        None,
        "double",
    );
    add_data_prop(
        out,
        "falsifiablePrediction",
        "falsifiable prediction",
        "可證偽預測",
        "Required falsifiable prediction for Hypothetical/IncertaeSedis profiles.",
        Some(&epistemic),
        "string",
    );
    add_data_prop(
        out,
        "sensoryBandwidthGap",
        "sensory bandwidth gap",
        "觀測頻寬落差",
        "Description of the observational gap for an IncertaeSedis entry.",
        Some(&epistemic),
        "string",
    );
    add_data_prop(
        out,
        "deprecationReason",
        "deprecation reason",
        "棄用原因",
        "Reason a SynonymDeprecated profile was retired.",
        Some(&epistemic),
        "string",
    );
    add_data_prop(
        out,
        "boundaryMaintenance",
        "boundary maintenance",
        "邊界維持",
        "Life criterion axis 1: active boundary maintenance.",
        Some(&life_criteria),
        "boolean",
    );
    add_data_prop(
        out,
        "metabolismOrInfoFlux",
        "metabolism or info flux",
        "代謝／資訊流",
        "Life criterion axis 2: sustained energy or information flux.",
        Some(&life_criteria),
        "boolean",
    );
    add_data_prop(
        out,
        "adaptiveResponse",
        "adaptive response",
        "適應性回饋",
        "Life criterion axis 3: adaptive response to environmental inputs.",
        Some(&life_criteria),
        "boolean",
    );
    add_data_prop(
        out,
        "descentWithModification",
        "descent with modification",
        "帶變異之傳承",
        "Life criterion axis 4: descent with modification.",
        Some(&life_criteria),
        "boolean",
    );
    add_data_prop(
        out,
        "componentRole",
        "component role",
        "組成角色",
        "Functional role played by a CompositeComponent.",
        Some(&component),
        "string",
    );
    add_data_prop(
        out,
        "mechanism",
        "mechanism",
        "作用機制",
        "Mechanism by which a CausalAgent induces a state overlay.",
        Some(&agent),
        "string",
    );
    add_data_prop(
        out,
        "plasticityTrigger",
        "plasticity trigger",
        "表型觸發因子",
        "Environmental or physiological trigger for PhenotypicPlasticity.",
        Some(&condition),
        "string",
    );
    add_data_prop(
        out,
        "sourceKind",
        "source kind",
        "文獻類型",
        "Kind of historical or observational source for an EvidenceRecord.",
        Some(&evidence),
        "string",
    );
    add_data_prop(
        out,
        "cultureOrRegion",
        "culture or region",
        "文化／地區",
        "Cultural or geographic provenance of an EvidenceRecord.",
        Some(&evidence),
        "string",
    );
    add_data_prop(
        out,
        "citation",
        "citation",
        "文獻引用",
        "Bibliographic or archival citation string.",
        Some(&evidence),
        "string",
    );
    add_data_prop(
        out,
        "languageOrCulture",
        "language or culture",
        "語言／文化",
        "Language or cultural context of a VernacularTerm.",
        Some(&vernacular),
        "string",
    );
    add_data_prop(
        out,
        "eraLabel",
        "era label",
        "時期標籤",
        "Human-readable era label for a VernacularMapping.",
        Some(&mapping),
        "string",
    );
    add_data_prop(
        out,
        "eraStartYear",
        "era start year",
        "起始年份",
        "Inclusive astronomical start year (negative for BCE) of a VernacularMapping.",
        Some(&mapping),
        "integer",
    );
    add_data_prop(
        out,
        "eraEndYear",
        "era end year",
        "結束年份",
        "Inclusive astronomical end year (negative for BCE) of a VernacularMapping.",
        Some(&mapping),
        "integer",
    );
    add_data_prop(
        out,
        "mappingNotes",
        "mapping notes",
        "映射備註",
        "Optional curation note for a VernacularMapping.",
        Some(&mapping),
        "string",
    );
}

/// Emits the complete OWL/RDFS/SKOS/PROV `TBox` ontology triples for `FOO-Spec`.
pub fn emit_tbox_triples() -> Vec<Triple> {
    let mut out = Vec::with_capacity(512);
    let ont = NamedNode::new_unchecked(FOO_ONTOLOGY_IRI);
    out.push(rdf_type(&ont, &ns_node(OWL_NS, "Ontology")));
    out.push(triple_lit(
        &ont,
        &ns_node(DCTERMS_NS, "title"),
        lang_literal("Forest of Origins Ontology (FOO-Spec)", "en"),
    ));
    out.push(triple_lit(
        &ont,
        &ns_node(DCTERMS_NS, "title"),
        lang_literal("《起源之林》系統分類本體論 (FOO-Spec)", "zh-Hant"),
    ));
    out.push(triple_lit(
        &ont,
        &ns_node(DCTERMS_NS, "description"),
        lang_literal(
            "Five-layer orthogonal taxonomy and ontology grounded in Universal Naturalism and Epistemic Optimism.",
            "en",
        ),
    ));
    out.push(triple_lit(
        &ont,
        &ns_node(OWL_NS, "versionInfo"),
        Literal::new_simple_literal(SCHEMA_VERSION),
    ));
    out.push(triple_node(
        &ont,
        &ns_node(DCTERMS_NS, "license"),
        &NamedNode::new_unchecked(CC_BY_4_0),
    ));
    out.push(triple_node(
        &ont,
        &ns_node(RDFS_NS, "seeAlso"),
        &NamedNode::new_unchecked(REPO_URL),
    ));

    emit_classes(&mut out);
    emit_enum_individuals(&mut out);
    emit_object_properties(&mut out);
    emit_datatype_properties(&mut out);
    out
}
