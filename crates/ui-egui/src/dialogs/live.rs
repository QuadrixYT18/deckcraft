//! Review › Live Session…: share the open presentation, join with an access code, or leave.
//! The dialog stays open while a session runs and shows its code, invitation link and people.

use craft::ui::contract::Bind;
use craft::ui::dialog::DialogHost;
use craft::ui::patterns::form_dialogs::{DialogFields, HostedParamDialog, Param, ParamDialog, ParamKind, ParamLayout, ParamResult};
use craft::ui::runtime::env::Label;
use serde_json::Value;

use crate::SlideApp;
use crate::live::Live;

/// Opens the dialog on "Leave" while a session runs, else on "Start".
pub(crate) fn open(app: &SlideApp, ctx: &egui::Context, _params: &Value) -> HostedParamDialog {
    let active = app.live.as_ref().is_some_and(Live::is_active);
    let server = app.services.live_net.as_ref().and_then(|n| n.page_origin()).unwrap_or_else(|| "http://localhost:8080".into());
    let mut fields = DialogFields::new();
    fields.set("action", if active { "leave" } else { "start" });
    fields.set("server", server);
    fields.set("name", app.session.prefs.author.clone());
    fields.set("code", "");
    HostedParamDialog::new(ctx, "live", fields, |fields| {
        let action = fields.text("action").unwrap_or("start").to_owned();
        let ok = match action.as_str() {
            "join" => tl!("Join"),
            "leave" => tl!("Leave"),
            _ => tl!("Start"),
        };
        let named = !fields.text("name").unwrap_or_default().trim().is_empty();
        let ready = match action.as_str() {
            "join" => named && !fields.text("code").unwrap_or_default().trim().is_empty(),
            "start" => named,
            _ => true,
        };
        let options = vec![
            ("start".to_owned(), Label::from(tl!("Share this presentation"))),
            ("join".to_owned(), Label::from(tl!("Join a session with an access code"))),
            ("leave".to_owned(), Label::from(tl!("Leave the session"))),
        ];
        ParamDialog::new(
            "live",
            tl!("Live Session"),
            vec![
                Param::new("action", tl!("What do you want to do?"), ParamKind::choice(options, Some("start".to_owned()))),
                Param::new("server", tl!("Server"), ParamKind::text("")).visible_when_in("action", ["start", "join"]),
                Param::new("name", tl!("Your name"), ParamKind::text("")).visible_when_in("action", ["start", "join"]),
                Param::new("code", tl!("Access code"), ParamKind::text("")).hint("ABCDE-FGHJK").visible_when("action", "join"),
            ],
        )
        .layout(ParamLayout::Document)
        .caption_column(true)
        .ok_label(ok.into())
        .ok_enabled(ready)
        .values(Bind::bound(fields))
    })
    .accept_stays_open()
}

/// Starts, joins or leaves, as the form says; a refusal shows in the dialog.
pub(crate) fn finish(app: &mut SlideApp, result: &ParamResult, _host: &mut DialogHost) -> Result<(), String> {
    if app.services.live_net.is_none() {
        return Err(tl!("Live sessions aren't available in this build.").to_owned());
    }
    let text = |key: &str| result.fields.text(key).unwrap_or_default().trim().to_owned();
    match text("action").as_str() {
        "leave" => {
            crate::live::leave(app);
            Ok(())
        }
        "join" => crate::live::join(app, &text("server"), &text("name"), &text("code")),
        _ => crate::live::start(app, &text("server"), &text("name")),
    }
}

/// The lines under the rows: how the session stands, its code and link, who is in it.
pub(crate) fn each_pass(app: &mut SlideApp, _ctx: &egui::Context, dialog: &mut HostedParamDialog) {
    dialog.set_notes(notes(app));
}

fn notes(app: &SlideApp) -> Vec<Label> {
    let mut out: Vec<Label> = vec![];
    if app.services.live_net.is_none() {
        out.push(Label::from(tl!("Live sessions aren't available in this build.")));
        return out;
    }
    let Some(live) = app.live.as_ref() else { return out };
    let (badge, _) = live.badge();
    out.push(Label::from(badge));
    if let Some(client) = &live.client
        && !client.title.is_empty()
    {
        out.push(Label::from(crate::i18n::fmt(tl!("Session: {title}"), &[("title", &client.title)])));
    }
    if let Some(code) = &live.code {
        out.push(Label::from(format!("{} {code}", tl!("Access code:"))));
    }
    if let Some(invite) = &live.invite {
        out.push(Label::from(format!("{} {invite}", tl!("Invitation link:"))));
    }
    if let Some(client) = &live.client {
        let people: Vec<String> = client.peers.iter().map(|p| format!("{} ({}{})", p.name, p.role.as_str(), if p.online { "" } else { ", offline" })).collect();
        if !people.is_empty() {
            out.push(Label::from(format!("{} {}", tl!("People:"), people.join(", "))));
        }
    }
    if let Some(error) = &live.error {
        out.push(Label::from(error.clone()));
    }
    out
}
