import type { Monograph, Subject } from "./model.js";
export const subjects: Subject[] = [
  {
    id: "evidence",
    name: "Evidence",
    x: 340,
    y: 214,
    z: 101,
    color: "#496f60",
    description:
      "Information used to support, qualify, or challenge an assertion.",
  },
  {
    id: "rust",
    name: "Rust",
    x: 105,
    y: 100,
    z: 38,
    color: "#967a4c",
    description:
      "A systems programming language and shared engineering subject.",
  },
  {
    id: "sansio",
    name: "Sans-I/O",
    x: 100,
    y: 330,
    z: 66,
    color: "#967a4c",
    description:
      "A design principle separating computation from environmental effects.",
  },
  {
    id: "systems",
    name: "Systems",
    x: 315,
    y: 57,
    z: 47,
    color: "#496f60",
    description: "Interacting components, boundaries and emergent behavior.",
  },
  {
    id: "jepa",
    name: "JEPA",
    x: 565,
    y: 72,
    z: 78,
    color: "#796992",
    description: "Joint-embedding predictive architectures.",
  },
  {
    id: "reasoning",
    name: "Reasoning",
    x: 570,
    y: 225,
    z: 59,
    color: "#796992",
    description: "Deriving, evaluating and revising conclusions.",
  },
  {
    id: "math",
    name: "Mathematics",
    x: 565,
    y: 375,
    z: 36,
    color: "#557a91",
    description: "Formal structures and quantitative relationships.",
  },
  {
    id: "verification",
    name: "Verification",
    x: 325,
    y: 390,
    z: 85,
    color: "#557a91",
    description:
      "Establishing whether a defined requirement or claim is satisfied.",
  },
];
export const links: [string, string][] = [
  ["rust", "sansio"],
  ["rust", "systems"],
  ["systems", "evidence"],
  ["sansio", "evidence"],
  ["sansio", "verification"],
  ["evidence", "jepa"],
  ["jepa", "reasoning"],
  ["evidence", "reasoning"],
  ["reasoning", "verification"],
  ["evidence", "verification"],
  ["verification", "math"],
  ["reasoning", "math"],
];
export const books: Monograph[] = [
  {
    id: "fabric",
    name: "FabricO11y",
    subtitle: "Architecture & engineering",
    curator: "Human curator",
    kind: "Engineering",
    color: "#dfe9e4",
    ink: "#496f60",
    cover: 0,
    subjects: ["evidence", "rust", "systems", "sansio", "verification"],
    chapters: [
      {
        title: "Foundations",
        body: [
          "Observability is more than a collection of metrics, logs and traces. It is the ability to reason about a system through the evidence it produces.",
          "This monograph examines the architectural boundaries, interfaces and principles through which raw observations become meaningful, inspectable records.",
        ],
      },
      {
        title: "Architecture",
        body: [
          "A system becomes easier to reason about when its responsibilities can be independently understood and verified.",
          "Separate the computational behavior of the domain from its environmental effects. A boundary must preserve the invariants of the underlying domain.",
        ],
      },
      {
        title: "Evidence model",
        body: [
          "An observation records what occurred. An assertion expresses an interpretation. The distinction preserves intellectual traceability.",
          "An evidence record should be attributable, contextual and capable of supporting or challenging a claim.",
        ],
      },
      {
        title: "Open questions",
        body: [
          "Which forms of evidence are sufficient to establish reproducibility? How should conflicting observations be reconciled?",
          "Record alternative explanations and the smallest experiment that would distinguish them.",
        ],
      },
    ],
  },
  {
    id: "latent",
    name: "Latent Intelligence",
    subtitle: "Representations & reasoning",
    curator: "Joint curatorship",
    kind: "Research",
    color: "#e6e2ec",
    ink: "#796992",
    cover: 1,
    subjects: ["jepa", "reasoning", "evidence", "verification"],
    chapters: [
      {
        title: "Introduction",
        body: [
          "An exploration of intelligence through predictive representations, world models and structured reasoning.",
          "How can a system learn useful abstractions without losing the ability to examine its own conclusions?",
        ],
      },
      {
        title: "JEPA",
        body: [
          "Predictive learning in representation space provides a research direction distinct from reconstructing every detail of an observation.",
          "The design questions include representation quality, collapse prevention, task transfer and predictive uncertainty.",
        ],
      },
      {
        title: "Experimental methods",
        body: [
          "Separate hypotheses, experimental conditions, observations and interpretations so that each result remains independently inspectable.",
        ],
      },
      {
        title: "Unresolved questions",
        body: [
          "How can useful representations remain stable while an intelligence continually adapts?",
        ],
      },
    ],
  },
  {
    id: "layer",
    name: "Layer Engineering",
    subtitle: "Principles & practice",
    curator: "Human curator",
    kind: "Engineering",
    color: "#eae2d2",
    ink: "#967a4c",
    cover: 2,
    subjects: ["rust", "sansio", "systems", "verification"],
    chapters: [
      {
        title: "The philosophy",
        body: [
          "Select abstractions, languages and mechanisms according to the responsibilities and invariants of each layer.",
          "The objective is not uniformity of implementation, but clarity of boundaries.",
        ],
      },
      {
        title: "Boundaries",
        body: [
          "A boundary is valuable when it limits the consequences of change and makes responsibilities independently testable.",
        ],
      },
      {
        title: "Language selection",
        body: [
          "Choose a language for its actual engineering properties rather than its ability to solve every possible problem.",
        ],
      },
      {
        title: "Tradeoffs",
        body: [
          "Every abstraction introduces constraints. Evaluate their cost against the benefits they provide.",
        ],
      },
    ],
  },
  {
    id: "celestial",
    name: "Celestial Mechanics",
    subtitle: "Mathematics & simulation",
    curator: "AI curator",
    kind: "Science",
    color: "#dce5eb",
    ink: "#557a91",
    cover: 3,
    subjects: ["math", "verification", "systems"],
    chapters: [
      {
        title: "Orbital foundations",
        body: [
          "A mathematical treatment of motion under gravitational interaction.",
          "The study of motion begins with a model of the system, its forces and its reference frame.",
        ],
      },
      {
        title: "Numerical integration",
        body: [
          "Explore the accuracy, stability and conservation properties of different integration methods.",
        ],
      },
      {
        title: "Reference frames",
        body: [
          "Distinguish inertial frames, rotating frames and local coordinate representations.",
        ],
      },
      {
        title: "Verification",
        body: [
          "Compare simulated trajectories against analytical solutions where available.",
        ],
      },
    ],
  },
];
export const editions = [
  {
    number: 3,
    date: "4 December 2026",
    title: "Expanded foundations",
    description: "New conceptual references and refined chapter structure.",
  },
  {
    number: 2,
    date: "27 November 2026",
    title: "Reorganized material",
    description:
      "Clarified boundaries and separated competing interpretations.",
  },
  {
    number: 1,
    date: "20 November 2026",
    title: "Initial curated collection",
    description:
      "Established the original subject, scope and selection of knowledge.",
  },
];
