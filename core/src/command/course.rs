//! Follows whether the steps lead anywhere: whether everything is done, and
//! whether the model goes round in circles without noticing.

use tokio::task::JoinHandle;

use crate::judge::{Judge, Standing};

/// In between it is left to the rules.
const FINISHED: f64 = 0.8;
const UNFINISHED: f64 = 0.3;
const STUCK: f64 = 0.8;
/// Fewer steps than this are no circle.
const FEWEST: usize = 4;

const THINK: &str = "yapılmadı: son adımların işi ilerletmiyor. Dur ve düşün: istenen ne, neler işe yaramadı, neden? Şimdi görüntüye bak ve başka bir yol seç: başka bir düğme, klavye kısayolu, find_on_page, ya da önce doğru aracı seçmek. İşe yaramayanı yineleme";
const GIVE_UP: &str =
    "yapılmadı: hâlâ ilerlemiyor. Başka bir şeye dokunma, neyi yapamadığını finish ile söyle";

pub struct Course {
    judge: Judge,
    asked: Option<JoinHandle<Option<Standing>>>,
    standing: Option<Standing>,
    /// How many steps there were, and how many when the model was told last.
    steps: usize,
    told_at: usize,
}

impl Course {
    pub fn new(judge: Judge) -> Self {
        Self {
            judge,
            asked: None,
            standing: None,
            steps: 0,
            told_at: 0,
        }
    }

    pub fn start_over(&mut self) {
        self.forget();
        (self.steps, self.told_at) = (0, 0);
    }

    /// Asks how it stands, while the model thinks about its next step.
    pub fn consider(&mut self, request: &str, steps: &[String]) {
        self.forget();
        self.steps = steps.len();
        if steps.is_empty() || !self.judge.is_there() {
            return;
        }
        let (judge, request, steps) = (self.judge.clone(), request.to_owned(), steps.to_vec());
        self.asked = Some(tokio::spawn(
            async move { judge.standing(request, steps).await },
        ));
    }

    /// What is known about the steps before the last one is worth nothing.
    fn forget(&mut self) {
        self.standing = None;
        if let Some(asked) = self.asked.take() {
            asked.abort();
        }
    }

    /// Waits for the judge, forever when nothing was asked.
    pub async fn judged(&mut self) {
        let Some(asked) = &mut self.asked else {
            return std::future::pending().await;
        };
        let standing = asked.await;
        self.asked = None;
        self.standing = standing.ok().flatten();
    }

    /// Whether everything is done, as far as that is clear.
    pub async fn is_finished(&mut self) -> Option<bool> {
        if self.asked.is_some() {
            self.judged().await;
        }
        match self.standing?.is_finished {
            FINISHED.. => Some(true),
            ..=UNFINISHED => Some(false),
            _ => None,
        }
    }

    /// Returns why the next step is not taken. The model is told once to think
    /// again, and then to give up.
    pub fn object(&mut self) -> Option<&'static str> {
        let is_stuck = self.standing.is_some_and(|it| it.is_stuck >= STUCK);
        if !is_stuck || self.steps < self.told_at + FEWEST {
            return None;
        }
        let is_first = self.told_at == 0;
        self.told_at = self.steps;
        Some(if is_first { THINK } else { GIVE_UP })
    }
}

impl Drop for Course {
    fn drop(&mut self) {
        self.forget();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_the_model_to_think_and_then_to_give_up() {
        let mut course = Course::new(Judge::none());
        let mut told = Vec::new();
        for steps in 1..=9 {
            course.steps = steps;
            course.standing = Some(Standing {
                is_finished: 0.0,
                is_stuck: 0.9,
            });
            told.extend(course.object().map(|it| (steps, it)));
        }
        assert_eq!(told, [(4, THINK), (8, GIVE_UP)]);
        course.start_over();
        assert_eq!(course.object(), None);
    }

    #[tokio::test]
    async fn leaves_what_is_unclear_to_the_rules() {
        let mut course = Course::new(Judge::none());
        assert_eq!(course.is_finished().await, None);
        for (is_finished, expected) in [(0.9, Some(true)), (0.5, None), (0.1, Some(false))] {
            let is_stuck = 0.0;
            course.standing = Some(Standing {
                is_finished,
                is_stuck,
            });
            assert_eq!(course.is_finished().await, expected);
        }
    }
}
