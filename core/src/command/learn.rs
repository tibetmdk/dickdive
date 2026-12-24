//! Turns finished tasks into habits, and habits back into actions.

use std::time::Instant;

use super::act::pick;
use super::habits::Deed;
use super::risk;
use super::run::Commander;
use crate::browser::Snapshot;
use crate::model::Action;

/// A habit that was just followed, in case it turns out to be wrong.
pub struct Followed {
    request: String,
    site: String,
}

impl Commander {
    /// Takes note of a request that a single action completed.
    pub(super) fn learn(&self, request: &str, action: &Action, snapshot: Option<&Snapshot>) {
        let Some(snapshot) = snapshot else {
            return;
        };
        let element = action
            .target()
            .and_then(|reference| pick(Some(snapshot), reference).ok())
            .map(|(_, element)| element);
        // What needs approval once needs it every time.
        if risk::question(action, element).is_some() {
            return;
        }
        let deed = match (action, element) {
            (Action::Open { address }, _) => Deed::Open {
                address: address.clone(),
            },
            (Action::Click { .. }, Some(element)) => Deed::Click {
                role: element.role.clone(),
                name: element.name.clone(),
            },
            _ => return,
        };
        let site = site(&snapshot.page.url);
        self.habits.lock().unwrap().note(request, site, deed);
    }

    /// Does what the request came down to before. Returns nothing when there is
    /// no habit for it, or when it does not fit the page.
    pub(super) async fn follow_habit(&self, request: &str) -> Option<String> {
        let started = Instant::now();
        let snapshot = self.browser.snapshot(true).await.ok()?;
        let site = site(&snapshot.page.url).to_owned();
        let deed = self.habits.lock().unwrap().recall(request, &site)?;
        let action = match deed {
            Deed::Open { address } => Action::Open { address },
            Deed::Click { role, name } => {
                let fits = |element: &&crate::browser::Element| {
                    element.role == role && element.name == name && !element.disabled
                };
                let element = snapshot.elements.iter().find(fits)?;
                Action::Click {
                    reference: element.reference,
                }
            }
        };
        if self
            .needs_approval(&action, Some(&snapshot))
            .await
            .ok()?
            .is_some()
        {
            return None;
        }
        let done = self.act(&action, Some(&snapshot)).await.ok()?;
        *self.followed.lock().unwrap() = Some(Followed {
            request: request.to_owned(),
            site,
        });
        Some(format!("{done} ({} ms)", started.elapsed().as_millis()))
    }

    /// Drops the habit that was followed last.
    pub(super) fn unlearn(&self) -> String {
        match self.followed.lock().unwrap().take() {
            Some(Followed { request, site }) => {
                self.habits.lock().unwrap().forget(&request, &site);
                format!("Unuttum. “{request}” için bir dahaki sefere yeniden düşünürüm.")
            }
            None => {
                "Neyi yanlış yaptığımı bilmiyorum, isteğini başka türlü söyler misin?".to_owned()
            }
        }
    }
}

/// The site an address belongs to: "https://a.com/b" is on "a.com".
fn site(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    rest.split(['/', '?', '#']).next().unwrap_or(rest)
}
