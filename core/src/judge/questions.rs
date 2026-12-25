//! What the judge is asked. The wording was measured on Turkish sentences, see
//! docs/PROGRESS.md; change it only together with a new measurement.

use serde_json::{Value, json};

pub fn meaning() -> Value {
    json!({
        "for_us": noul(
            "The microphone of a desktop voice assistant stays open. The person also talks to people in the room, on the phone and to friends in a voice chat. Was `last_words` (Turkish) said to the assistant?",
            "Something the assistant can do on this computer (apps, tabs, windows, media, volume, scrolling, clicking, typing, drawing, searching), a question about the screen, the computer or general knowledge, a reply to `assistant_said`, or a short correction or follow-up to `last_request`, such as 'no, the left one', 'go back', 'try again', 'a bit more', 'what does this mean'",
            "Said to another human: calls somebody by a name or a word like mum, bro, teacher or honey, answers the phone, asks for something only another person can do, makes plans, chats, or reacts to a game",
        ),
        "repeats": noul(
            "A desktop assistant carries out `request` (Turkish) on the screen. Does the person want the very same action, such as one click or key press, done several times or on every item of a list?",
            "A count of repetitions ('5 times'), 'all of them', 'each one', 'until the end', 'keep doing'",
            "One thing, or several different things, each done once. 'Tekrar' meaning 'try again' or 'open it again', 'her' as part of an ordinary phrase, and numbers that are names, dates or ranks do not count",
        ),
    })
}

pub fn standing() -> Value {
    json!({
        "finished": noul(
            "A desktop assistant carried out `steps` for `request` (Turkish). Do the steps that worked cover every single thing that was asked for?",
            "Each thing that was asked for has a step that did it. Opening something with its address or name counts",
            "At least one thing asked for has no step yet, or its step changed nothing, or only the way to it was opened",
        ),
        "stuck": noul(
            "A desktop assistant is carrying out `request` (Turkish). Is it stuck, judging by `steps`?",
            "It goes back and forth, undoes and redoes the same thing, or tries the same thing again and again although nothing changes",
            "Each step brings it closer, or it repeats a step because the request is about many items or a long way, or it found the way after one miss",
        ),
    })
}

pub fn harm() -> Value {
    json!({
        "harm": noul(
            "Would clicking the item called `name` in `app` right away do something that is hard to undo or that reaches other people? `effect` is what is expected of it, if known.",
            "Deletes, resets, pays, orders, subscribes, sends, posts, calls, removes or bans someone, leaves a group, closes an account",
            "Opens, shows, plays, searches, selects, closes a panel, likes, mutes, adds to a cart, or only opens a menu or dialog. A folder, title or list whose name contains such a word",
        ),
    })
}

fn noul(question: &str, yes: &str, no: &str) -> Value {
    json!({
        "type": "noul",
        "instructions": question,
        "criteria": { "true": yes, "false": no },
    })
}
