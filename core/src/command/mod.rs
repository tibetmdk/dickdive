//! Understands typed commands and carries them out.

mod act;
mod aiming;
mod approval;
mod caution;
mod consent;
mod converse;
mod doer;
mod eyes;
mod habits;
mod learn;
mod listen;
mod live;
mod lookup;
mod matching;
mod missed;
mod notes;
mod parse;
mod phrase;
mod progress;
mod queue;
mod reflex;
mod reply;
mod risk;
mod run;
mod scope;
mod sight;
mod sites;
mod talk;
mod task;
mod waiting;
mod watch;

pub use habits::Habits;
pub use listen::Purpose;
pub use matching::fold;
pub use run::Commander;
