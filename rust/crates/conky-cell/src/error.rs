//! The cell's own errors. Each message says what was wrong and what to do next, in one line.

use core::fmt;

use conky_link::Identity;

/// What is wrong with text that was read as a description, or given as part of one.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Fault {
    /// The text is not UTF-8.
    NotText,
    /// The first field is not `cell: 1`.
    FirstLine,
    /// The text does not start with a line `---`.
    NoFrontmatter,
    /// The frontmatter has no closing line `---`.
    Unclosed,
    /// The body does not end with a line feed.
    BodyNotEnded,
    /// A line of the frontmatter is not a field line or a line under a field.
    BadLine,
    /// A field that must appear is missing.
    Missing(&'static str),
    /// A field appears twice.
    Twice(String),
    /// A field that holds one value has lines under it.
    UnderField(&'static str),
    /// A further field has a name the description holds itself.
    Reserved(&'static str),
    /// The identity is not one.
    Identity,
    /// A plain value that is to be written between single quotes.
    Unquoted,
    /// A value between single quotes that is not closed, or has a quote that is not doubled.
    BadQuote,
    /// The lines under a field are not a block sequence of block mappings.
    NotASequence,
    /// The description would be longer than the limit.
    TooLong,
    /// The block sequence has no entry at this index.
    NoSuchEntry(usize),
    /// The text is not YAML: what the reader said.
    NotYaml(String),
    /// A field or key of admission is not identities separated by one space, none twice.
    BadAdmit,
}

/// What went wrong, in the cell's own words. No dependency's error text is passed on by itself.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// A name is not one a cell may have.
    BadName {
        /// What is wrong with it.
        why: &'static str,
    },
    /// Text is not a description.
    BadDescription(Fault),
    /// A description is longer than the limit.
    TooLong {
        /// The limit, in bytes.
        limit: usize,
    },
    /// Text offered as a further field or a body of a description is not one.
    BadFurther(Fault),
    /// The home already holds something of a cell.
    HomeHoldsCell {
        /// The home, as text.
        home: String,
    },
    /// The home holds no cell.
    NoCell {
        /// The home, as text.
        home: String,
    },
    /// The home holds part of a cell.
    PartOfCell {
        /// The home, as text.
        home: String,
        /// The file that is missing.
        missing: &'static str,
    },
    /// The description in the home names another identity than the secret beside it.
    NotTheSecrets {
        /// The home, as text.
        home: String,
    },
    /// The file `secret` is not 64 lowercase hexadecimal characters and a line feed.
    BadSecretFile {
        /// The file.
        file: String,
    },
    /// A file or folder could not be written.
    CannotWrite {
        /// The file or folder.
        path: String,
    },
    /// The description could not be rewritten in its home.
    CannotRewrite {
        /// The file that could not be written.
        path: String,
    },
    /// A rewrite is refused.
    BadRewrite {
        /// What is wrong with it.
        why: String,
    },
    /// A file could not be read.
    CannotRead {
        /// The file.
        path: String,
    },
    /// The cell is running already.
    Running,
    /// A stop arrived while the cell was starting.
    StoppedWhileStarting,
    /// A protocol label cannot be registered: it is the cell's own, or it was given twice.
    BadLabel {
        /// The label.
        label: String,
    },
    /// The cell is not running.
    NotRunning,
    /// The endpoint that was opened is not the one of the cell's secret.
    OpenedOtherSecret {
        /// The identity of the cell.
        cell: Identity,
        /// The identity of the endpoint that was opened.
        endpoint: Identity,
    },
    /// What answered does not speak the cell's protocol.
    NotACell {
        /// The label that was refused.
        label: String,
    },
    /// The description told is not that of the cell reached.
    NotThatCell {
        /// The identity the link proved.
        reached: Identity,
        /// The identity the description names.
        told: Identity,
    },
    /// The cell asked refused it: its identity is not on the `admit` the cell reads.
    NotAdmitted {
        /// The identity that refused.
        by: Identity,
    },
    /// The link settings given to a start admit an identity or carry a decision.
    AdmissionInCode,
    /// The link failed, and keeps its meaning.
    Link(conky_link::Error),
}

/// The cell's result type.
pub type Result<T> = core::result::Result<T, Error>;

impl From<conky_link::Error> for Error {
    fn from(e: conky_link::Error) -> Self {
        match e {
            conky_link::Error::ProtocolRefused { label } => Self::NotACell { label },
            other => Self::Link(other),
        }
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotText => f.write_str("it is not UTF-8 text"),
            Self::FirstLine => f.write_str("its first field is not `cell: 1`"),
            Self::NoFrontmatter => f.write_str("page does not start with frontmatter"),
            Self::Unclosed => f.write_str("frontmatter is not closed"),
            Self::BodyNotEnded => f.write_str("the body does not end with a line feed"),
            Self::BadLine => f.write_str(
                "a line of the frontmatter is not a lowercase field name, a colon, a space and a value, and does not start with a space or a hyphen under a field",
            ),
            Self::Missing(field) => write!(f, "the field `{field}` is missing"),
            Self::Twice(field) => write!(f, "the field `{field}` appears twice"),
            Self::UnderField(field) => write!(f, "the field `{field}` has lines under it"),
            Self::Reserved(field) => write!(f, "the field `{field}` is the description's own"),
            Self::Identity => f.write_str(
                "its identity is not 64 lowercase hexadecimal characters that spell a public key",
            ),
            Self::Unquoted => f.write_str(
                "a value is plain and is to be written between single quotes, with each single quote in it doubled",
            ),
            Self::BadQuote => f.write_str(
                "a value between single quotes is not closed or holds a single quote that is not doubled",
            ),
            Self::NotASequence => f.write_str(
                "the lines are not a block sequence of block mappings, each entry beginning `- key: value`",
            ),
            Self::TooLong => f.write_str("the description would be longer than the limit"),
            Self::NoSuchEntry(at) => write!(f, "the sequence has no entry {at}"),
            Self::NotYaml(why) => write!(f, "the frontmatter is not YAML ({why})"),
            Self::BadAdmit => f.write_str(
                "`admit` is identities separated by one space, none twice, each 64 lowercase hexadecimal characters",
            ),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadName { why } => write!(
                f,
                "that is not a name ({why}): a name is 1 to 64 characters with no control character and no space at its start or end, so choose another"
            ),
            Self::BadDescription(fault) => write!(
                f,
                "that is not a description ({fault}): a description is a document in the form of a page, a line `---`, frontmatter whose first field is `cell: 1` and that holds `identity` and `name`, a line `---` and a Markdown body ended by a line feed, so ask the cell again or read its home"
            ),
            Self::TooLong { limit } => write!(
                f,
                "the description is longer than {limit} bytes: a cell that sends more is not one to trust, so do not ask it again"
            ),
            Self::BadFurther(fault) => write!(
                f,
                "that is not a further field or a body ({fault}): a further field is a field line of a lowercase name, a colon, a space and a value, with any lines under it that start with a space or a hyphen, and it is not `cell`, `identity` or `name`; a body ends with a line feed and the whole description is at most 4096 bytes, so change what is given"
            ),
            Self::HomeHoldsCell { home } => write!(
                f,
                "the home {home} already holds a cell: open the cell that is there, or name another home"
            ),
            Self::NoCell { home } => write!(
                f,
                "the home {home} holds no cell: make one there first, or name the home that holds it"
            ),
            Self::PartOfCell { home, missing } => write!(
                f,
                "the home {home} holds only part of a cell and the file `{missing}` is missing: restore that file, or make a cell in another home"
            ),
            Self::NotTheSecrets { home } => write!(
                f,
                "the description in {home} names another identity than the secret beside it, so the two do not belong together: put back the files of one cell"
            ),
            Self::BadSecretFile { file } => write!(
                f,
                "the file {file} is not a secret (64 lowercase hexadecimal characters and a line feed): restore it from where it was kept"
            ),
            Self::CannotWrite { path } => write!(
                f,
                "{path} could not be written: name a folder that can be written, or use the memory home"
            ),
            Self::CannotRewrite { path } => write!(
                f,
                "{path} could not be written: make the folder writable, or use the memory home; the cell still gives the description it had"
            ),
            Self::BadRewrite { why } => write!(
                f,
                "the rewrite is refused ({why}): a rewrite keeps `cell: 1`, the cell's identity and its name, has the form of a description and is at most 4096 bytes, so change what is given"
            ),
            Self::CannotRead { path } => write!(
                f,
                "{path} could not be read: check that it is there and that this process may read it"
            ),
            Self::Running => write!(f, "the cell is running: stop it before it is started again"),
            Self::StoppedWhileStarting => write!(
                f,
                "the cell was stopped while it was starting: start it again if it is wanted"
            ),
            Self::BadLabel { label } => write!(
                f,
                "the label `{label}` cannot be registered: a label is registered once, and `conky/cell/1` is the cell's own, so register each other label once"
            ),
            Self::NotRunning => write!(
                f,
                "the cell is not running: start it, or ask from an endpoint that is open"
            ),
            Self::OpenedOtherSecret { cell, endpoint } => write!(
                f,
                "the endpoint opened is {endpoint} and the cell is {cell}: open the endpoint from the secret the cell hands over"
            ),
            Self::NotACell { label } => write!(
                f,
                "what answered is not a cell that speaks `{label}`: check the identity and the address, or ask something that is a cell"
            ),
            Self::NotThatCell { reached, told } => write!(
                f,
                "the description is not that of the cell reached: {reached} was reached and the description names {told}, so do not trust this answer"
            ),
            Self::NotAdmitted { by } => write!(
                f,
                "{by} refused this endpoint: write this identity in the `admit` of that cell's description, or ask another cell"
            ),
            Self::AdmissionInCode => f.write_str(
                "the link settings admit an identity or carry a decision: who a cell admits is written in its description's `admit`, so start it with settings that admit nobody",
            ),
            Self::Link(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for Error {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Link(e) => Some(e),
            _ => None,
        }
    }
}
