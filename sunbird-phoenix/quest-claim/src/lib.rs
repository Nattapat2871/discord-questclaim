//! Discord-QuestClaim for Sunbird (Discord Phoenix), ported from the
//! Electron/Vesktop devtools script v6.10 by Nattapat2871.
//!
//! What maps to what:
//! - the status overlay is a user panel above the account row, with the
//!   accept-quests, GitHub and close buttons;
//! - `nam.close()` is the panel's close button and the Stop button in
//!   Settings > Sunbird > Quest Claim;
//! - `nam.debugVesktop()` is the Diagnostics button there;
//! - the accept-quests menu is a dialog with a checkbox per quest and Select
//!   All;
//! - Phoenix has no webpack `RunningGameStore` or `ApplicationStreamingStore`
//!   to patch, so play and stream quests send `/quests/{id}/heartbeat`
//!   themselves, the same endpoint the activity quests already used. "Real
//!   activity only" mode instead waits for progress from a game or stream you
//!   really run, as the Vesktop path did.

use std::{
   cell::RefCell,
   collections::HashMap,
};

use exports::sunbird::plugin::ui_handler::Event;
use sunbird_sdk::Slot;
use sunbird::plugin::{
   discord::get,
   discord_write::{
      Write,
      WriteMethod,
      send,
   },
   host::{
      current_user,
      defer,
      now,
      running_on,
      sleep,
      sunbird_version,
   },
   json::Value,
   log::{
      Level,
      write as log_write,
   },
   settings::{
      self,
      Kind,
      Spec,
      SwitchSpec,
   },
   types::{
      Icon,
      Place,
   },
   ui::{
      Align,
      Button,
      ButtonStyle,
      Checkbox,
      Component,
      Dialog,
      DialogSize,
      Mounted,
      Node,
      Panel,
      PanelButton,
      PanelProgress,
      Progress,
      Scroll,
      Shortcut,
      Space,
      Stack,
      Text,
      TextStyle,
      UserPanel,
      add_shortcut,
      add_user_panel,
      copy,
      mount,
      notify,
      open_dialog,
      open_url,
      toast,
   },
};

const PREFIX: &str = "[Discord-QuestClaim]";
const GITHUB: &str = "https://github.com/Nattapat2871/discord-questclaim";

// Tags.
const TAG_LOOP: u32 = 1;
const TAG_PANEL_ENROLL: u32 = 10;
const TAG_PANEL_GITHUB: u32 = 11;
const TAG_PANEL_CLOSE: u32 = 12;
const TAG_DIALOG: u32 = 20;
const TAG_SELECT_ALL: u32 = 21;
const TAG_CANCEL: u32 = 22;
const TAG_ACCEPT: u32 = 23;
const TAG_HEADER: u32 = 30;
const TAG_SHORTCUT: u32 = 31;
const TAG_TOGGLE: u32 = 32;
const TAG_REFRESH: u32 = 33;
const TAG_GITHUB: u32 = 34;
const TAG_DIAG: u32 = 35;
const TAG_QUEST_BASE: u32 = 1000;

/// The script's list icon, for the header button.
const LIST_ICON: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="#b5bac1"><path d="M4 6H2v14c0 1.1.9 2 2 2h14v-2H4V6zm16-4H8c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h12c1.1 0 2-.9 2-2V4c0-1.1-.9-2-2-2zm-1 9H9V9h10v2zm-4 4H9v-2h6v2zm4-8H9V5h10v2z"/></svg>"##;

// Settings keys.
const KEY_START: &str = "start";
const KEY_STOP: &str = "stop";
const KEY_ENROLL: &str = "enroll";
const KEY_DIAGNOSTICS: &str = "diagnostics";
const KEY_AUTOSTART: &str = "autostart";
const KEY_REAL_ONLY: &str = "real-only";
const KEY_NOTIFY: &str = "notify";
const KEY_PANEL: &str = "panel";

/// Heartbeats every 20 s, so the 4-beat stall guard trips after about
/// 1.5 minutes, as the script's did.
const HEARTBEAT_MS: u32 = 20_000;
/// A quest that failed for good waits this long before another try.
const SKIP_MS: u64 = 5 * 60_000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Task {
   WatchVideo,
   WatchVideoOnMobile,
   PlayOnDesktop,
   StreamOnDesktop,
   PlayActivity,
}

impl Task {
   const ALL: [Self; 5] = [
      Self::WatchVideo,
      Self::WatchVideoOnMobile,
      Self::PlayOnDesktop,
      Self::StreamOnDesktop,
      Self::PlayActivity,
   ];

   const fn key(self) -> &'static str {
      match self {
         Self::WatchVideo => "WATCH_VIDEO",
         Self::WatchVideoOnMobile => "WATCH_VIDEO_ON_MOBILE",
         Self::PlayOnDesktop => "PLAY_ON_DESKTOP",
         Self::StreamOnDesktop => "STREAM_ON_DESKTOP",
         Self::PlayActivity => "PLAY_ACTIVITY",
      }
   }

   const fn icon(self) -> &'static str {
      match self {
         Self::PlayOnDesktop => "🎮",
         Self::StreamOnDesktop => "🎥",
         Self::WatchVideo | Self::WatchVideoOnMobile => "📺",
         Self::PlayActivity => "🧩",
      }
   }
}

struct Quest {
   id:             String,
   name:           String,
   app_name:       String,
   app_id:         Option<String>,
   task:           Task,
   target:         u64,
   progress:       u64,
   enrolled:       bool,
   completed:      bool,
   claimed:        bool,
   expired:        bool,
}

impl Quest {
   fn title(&self) -> String {
      format!("[{}] {} / {}", self.task.icon(), self.app_name, self.name)
   }

   fn state(&self) -> String {
      if self.claimed {
         "🎁 Claimed".to_owned()
      } else if self.completed {
         "✅ Completed, claim it on the Quests page".to_owned()
      } else if self.expired {
         "⌛ Expired".to_owned()
      } else if self.enrolled {
         format!("⏳ {}/{}s ({})", self.progress, self.target, self.task.key())
      } else {
         "Not accepted yet".to_owned()
      }
   }

   /// Running first, then not accepted, completed, claimed, expired.
   fn rank(&self) -> u8 {
      match (self.enrolled, self.completed, self.claimed, self.expired) {
         (_, _, _, true) => 4,
         (_, _, true, _) => 3,
         (_, true, _, _) => 2,
         (false, ..) => 1,
         _ => 0,
      }
   }
}

/// The control dialog the header button opens: the script's overlay and its
/// accept-quests menu in one place.
struct Control {
   _mounted:   Mounted,
   title:      Node,
   sub:        Node,
   bar:        Option<Node>,
   toggle:     Node,
   select_all: Option<Node>,
   boxes:      Vec<(Node, String, String, bool)>,
}

#[derive(Clone, Default)]
struct Shown {
   title:    String,
   subtitle: String,
   progress: Option<(u64, u64)>,
}

#[derive(Default)]
struct State {
   panel:      Option<UserPanel>,
   /// Bumped on every start and stop; a loop runs while its generation is
   /// current.
   generation: u64,
   running:    bool,
   dialog:     Option<Control>,
   buttons:    Vec<(Mounted, Node)>,
   shortcut:   Option<Mounted>,
   shown:      Shown,
   /// Quest id to the time it may be tried again.
   skipped:    HashMap<String, u64>,
}

thread_local! {
   static STATE: RefCell<State> = RefCell::default();
}

// ---------------------------------------------------------------- helpers

fn log(text: &str) {
   log_write(Level::Info, &format!("{PREFIX} {text}"));
}

fn warn(text: &str) {
   log_write(Level::Warn, &format!("{PREFIX} {text}"));
}

fn alive(generation: u64) -> bool {
   STATE.with_borrow(|state| state.running && state.generation == generation)
}

fn switch(key: &str, default: bool) -> bool {
   match settings::get(key) {
      settings::Value::Switch(on) => on,
      _ => default,
   }
}

fn field(value: &Value, path: &[&str]) -> Option<Value> {
   let (first, rest) = path.split_first()?;
   let next = value.get(first)?;
   if rest.is_empty() { Some(next) } else { field(&next, rest) }
}

fn text(value: &Value, path: &[&str]) -> Option<String> {
   field(value, path)?.text().filter(|text| !text.is_empty())
}

fn number(value: &Value, path: &[&str]) -> Option<f64> {
   field(value, path)?.number()
}

fn mmss(seconds: u64) -> String {
   format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

/// Days since 1970-01-01 for a proleptic Gregorian date.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
   let year = if month <= 2 { year - 1 } else { year };
   let era = year.div_euclid(400);
   let yoe = year - era * 400;
   let mp = (month + 9) % 12;
   let doy = (153 * mp + 2) / 5 + day - 1;
   let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
   era * 146_097 + doe - 719_468
}

/// `2026-12-31T23:59:59.000+00:00` or `...Z` to milliseconds since the epoch.
fn parse_iso_ms(iso: &str) -> Option<i64> {
   let bytes = iso.as_bytes();
   let num = |range: std::ops::Range<usize>| iso.get(range)?.parse::<i64>().ok();
   let days = days_from_civil(num(0..4)?, num(5..7)?, num(8..10)?);
   let mut ms = ((days * 24 + num(11..13)?) * 60 + num(14..16)?) * 60_000 + num(17..19)? * 1000;
   let mut at = 19;
   if bytes.get(at) == Some(&b'.') {
      at += 1;
      let start = at;
      while bytes.get(at).is_some_and(u8::is_ascii_digit) {
         at += 1;
      }
      let digits = &iso[start..at.min(start + 3)];
      if let Ok(frac) = digits.parse::<i64>() {
         ms += frac * 10_i64.pow(3 - u32::try_from(digits.len()).unwrap_or(3));
      }
   }
   match bytes.get(at) {
      Some(b'+' | b'-') => {
         let sign = if bytes[at] == b'+' { 1 } else { -1 };
         let offset = num(at + 1..at + 3)? * 60 + num(at + 4..at + 6).unwrap_or(0);
         ms -= sign * offset * 60_000;
      },
      _ => {},
   }
   Some(ms)
}

/// The script's `getAppId`: the usual fields, then a deep search for a
/// 17+ digit id under an application-id-like key that isn't the quest's own.
fn app_id(quest: &Value, quest_id: &str) -> Option<String> {
   for path in [
      &["config", "application", "id"][..],
      &["config", "application_id"],
      &["config", "applicationId"],
      &["application_id"],
      &["applicationId"],
      &["targeted_application_id"],
   ] {
      if let Some(id) = text(quest, path) {
         return Some(id);
      }
   }
   fn deep(value: &Value, quest_id: &str) -> Option<String> {
      for (key, child) in value.entries() {
         let lower = key.to_lowercase();
         if (lower.contains("applicationid") || lower.contains("application_id") || key == "id")
            && let Some(id) = child.text()
            && id.len() >= 17
            && id != quest_id
         {
            return Some(id);
         }
         if let Some(found) = deep(&child, quest_id) {
            return Some(found);
         }
         for item in child.items() {
            if let Some(found) = deep(&item, quest_id) {
               return Some(found);
            }
         }
      }
      None
   }
   quest
      .get("config")
      .and_then(|config| deep(&config, quest_id))
      .or_else(|| deep(quest, quest_id))
}

fn parse_quest(value: &Value) -> Option<Quest> {
   let id = text(value, &["id"])?;
   let config = field(value, &["config", "task_config"])
      .or_else(|| field(value, &["config", "task_config_v2"]))?;
   let tasks = config.get("tasks")?;
   let task = Task::ALL
      .into_iter()
      .find(|task| tasks.get(task.key()).is_some())?;
   let target = number(&tasks, &[task.key(), "target"]).unwrap_or(0.0).max(0.0) as u64;
   let config_version = field(value, &["config", "config_version"])
      .and_then(|version| version.integer())
      .unwrap_or(2);
   let progress = if config_version == 1 && task == Task::StreamOnDesktop {
      number(value, &["user_status", "stream_progress_seconds"])
   } else {
      number(value, &["user_status", "progress", task.key(), "value"])
   }
   .unwrap_or(0.0)
   .max(0.0) as u64;
   let name = text(value, &["config", "messages", "quest_name"])
      .unwrap_or_else(|| "Unknown Quest".to_owned());
   let app_name = text(value, &["config", "application", "name"]).unwrap_or_else(|| name.clone());
   let expires = text(value, &["config", "expires_at"]).and_then(|at| parse_iso_ms(&at));
   let now_ms = i64::try_from(now()).unwrap_or(i64::MAX);
   Some(Quest {
      app_id: app_id(value, &id),
      enrolled: text(value, &["user_status", "enrolled_at"]).is_some(),
      completed: text(value, &["user_status", "completed_at"]).is_some(),
      claimed: text(value, &["user_status", "claimed_at"]).is_some(),
      expired: expires.is_some_and(|at| at <= now_ms),
      id,
      name,
      app_name,
      task,
      target,
      progress,
   })
}

async fn fetch_quests() -> Result<Vec<Quest>, String> {
   let response = get("/quests/@me".to_owned())
      .await
      .map_err(|err| format!("{err:?}"))?;
   if !(200..300).contains(&response.status) {
      return Err(format!("HTTP {}", response.status));
   }
   let json = Value::parse(&response.body).ok_or("bad JSON")?;
   Ok(json
      .get("quests")
      .map(|quests| quests.items())
      .unwrap_or_default()
      .iter()
      .filter_map(parse_quest)
      .collect())
}

/// Posts `body` to `path`, waiting out one rate limit.
async fn post(path: String, body: String) -> Result<Value, (u16, String)> {
   let write = || {
      Write {
         method: WriteMethod::Post,
         path:   path.clone(),
         body:   Some(body.clone()),
      }
   };
   let mut response = send(write()).await.map_err(|err| (0, format!("{err:?}")))?;
   if response.status == 429 {
      let wait = Value::parse(&response.body)
         .and_then(|body| body.get("retry_after")?.number())
         .unwrap_or(10.0);
      warn(&format!("Rate limited. Waiting for {wait} seconds..."));
      status("Rate Limited", &format!("Retrying in {}s...", wait.ceil()), None);
      sleep((wait * 1000.0 + 1000.0).clamp(0.0, 3_600_000.0) as u32).await;
      response = send(write()).await.map_err(|err| (0, format!("{err:?}")))?;
   }
   let json = Value::parse(&response.body);
   if (200..300).contains(&response.status) {
      return Ok(json.unwrap_or_else(|| Value::parse("{}").expect("literal")));
   }
   let message = json
      .and_then(|body| body.get("message")?.text())
      .unwrap_or_else(|| format!("HTTP {}", response.status));
   Err((response.status, message))
}

// --------------------------------------------------------------------- UI

fn panel_buttons() -> Vec<PanelButton> {
   vec![
      PanelButton {
         tag:    TAG_HEADER,
         label:  "Open".to_owned(),
         icon:   None,
         active: true,
      },
      PanelButton {
         tag:    TAG_PANEL_ENROLL,
         label:  "Accept".to_owned(),
         icon:   None,
         active: false,
      },
      PanelButton {
         tag:    TAG_PANEL_GITHUB,
         label:  "GitHub".to_owned(),
         icon:   None,
         active: false,
      },
      PanelButton {
         tag:    TAG_PANEL_CLOSE,
         label:  "Close".to_owned(),
         icon:   None,
         active: false,
      },
   ]
}

fn line(value: &str, style: TextStyle, color: Option<u32>) -> Component {
   Component::Text(Text {
      value: value.to_owned(),
      style,
      color,
   })
}

fn bar(progress: Option<(u64, u64)>) -> Progress {
   let (value, label) = match progress {
      Some((done, target)) => {
         let value = if target == 0 { 1.0 } else { (done as f32 / target as f32).min(1.0) };
         (value, format!("{done}/{target}s"))
      },
      None => (0.0, "idle".to_owned()),
   };
   Progress {
      value,
      label,
   }
}

fn toggle_look(running: bool) -> Component {
   Component::Button(Button {
      label:    if running { "Stop" } else { "Start" }.to_owned(),
      icon:     None,
      style:    if running { ButtonStyle::Danger } else { ButtonStyle::Primary },
      active:   false,
      disabled: false,
   })
}

/// The overlay's two lines, plus a bar when a quest is running, on the
/// status panel and in the control dialog when it is open.
fn status(title: &str, subtitle: &str, progress: Option<(u64, u64)>) {
   let shown = Shown {
      title:    title.to_owned(),
      subtitle: subtitle.to_owned(),
      progress,
   };
   let panel = Panel {
      image:    None,
      title:    format!("{PREFIX}\n{title}"),
      subtitle: subtitle.to_owned(),
      progress: progress.map(|(done, target)| {
         PanelProgress {
            value: if target == 0 { 1.0 } else { (done as f32 / target as f32).min(1.0) },
            start: format!("{done}s"),
            end:   format!("{target}s"),
         }
      }),
      buttons:  panel_buttons(),
   };
   STATE.with_borrow_mut(|state| {
      if let Some(user_panel) = &state.panel {
         user_panel.update(Some(&panel));
      }
      if let Some(control) = &state.dialog {
         let _ = control.title.update(&line(title, TextStyle::Heading, None));
         let _ = control.sub.update(&line(subtitle, TextStyle::Muted, None));
         if let Some(node) = &control.bar {
            let _ = node.update_progress(&bar(progress));
         }
      }
      state.shown = shown;
   });
}

fn show_progress(app: &str, done: u64, target: u64, label: &str) {
   let left = target.saturating_sub(done);
   status(
      &format!("{label}: {app}"),
      &format!("Progress: {done}/{target}s (Left: {})", mmss(left)),
      Some((done, target)),
   );
}

fn success(text: &str) {
   log(text);
   if switch(KEY_NOTIFY, true) {
      notify("Discord-QuestClaim", Some(text), false);
   }
}

fn node(tag: u32, component: &Component) -> Result<Node, String> {
   Node::create(tag, component).map_err(|err| format!("{err:?}"))
}

fn column(gap: Space) -> Component {
   Component::Column(Stack {
      gap,
      align: Align::Stretch,
      wrap: false,
   })
}

fn row() -> Component {
   Component::Row(Stack {
      gap:   Space::Sm,
      align: Align::Center,
      wrap:  true,
   })
}

fn button(tag: u32, label: &str, style: ButtonStyle) -> Result<Node, String> {
   node(tag, &Component::Button(Button {
      label: label.to_owned(),
      icon: None,
      style,
      active: false,
      disabled: false,
   }))
}

/// The plugin's icon in the server rail, beside Mute in the account row, and
/// in the channel header, plus Ctrl+Shift+Q. Phoenix has no plugin slot in
/// the title bar beside the inbox.
fn mount_entry_points() {
   let icons = || {
      [
         Some(Icon::Svg(LIST_ICON.to_owned())),
         Some(Icon::Mana("Quests".to_owned())),
         Some(Icon::Mana("Gift".to_owned())),
         None,
      ]
   };
   let mut mounted = Vec::new();
   for slot in [Slot::ServerList, Slot::AccountActions, Slot::HeaderActions] {
      let found = icons().into_iter().find_map(|icon| {
         let style = if icon.is_some() { ButtonStyle::Icon } else { ButtonStyle::Secondary };
         let node = Node::create(TAG_HEADER, &Component::Button(Button {
            label: "Quest Claim".to_owned(),
            icon,
            style,
            active: false,
            disabled: false,
         }))
         .ok()?;
         match mount(slot.name(), &node) {
            Ok(held) => Some((held, node)),
            Err(err) => {
               warn(&format!("{} refused the button: {err:?}", slot.name()));
               None
            },
         }
      });
      match found {
         Some(entry) => {
            log(&format!("Button in {}", slot.name()));
            mounted.push(entry);
         },
         None => warn(&format!("No button in {}", slot.name())),
      }
   }
   let shortcut = add_shortcut(TAG_SHORTCUT, &Shortcut {
      key:   "Q".to_owned(),
      ctrl:  true,
      shift: true,
      alt:   false,
   })
   .inspect_err(|err| warn(&format!("No shortcut: {err:?}")))
   .ok();
   STATE.with_borrow_mut(|state| {
      state.buttons = mounted;
      state.shortcut = shortcut;
   });
}

/// Opens the control dialog, or rebuilds it with fresh quests when open.
async fn open_control() {
   let quests = match fetch_quests().await {
      Ok(quests) => quests,
      Err(err) => {
         toast(&format!("Could not load quests: {err}"));
         Vec::new()
      },
   };
   STATE.with_borrow_mut(|state| state.dialog = None);
   match build_control(quests) {
      Ok(control) => STATE.with_borrow_mut(|state| state.dialog = Some(control)),
      Err(err) => toast(&format!("Could not open Quest Claim: {err}")),
   }
}

fn build_control(mut quests: Vec<Quest>) -> Result<Control, String> {
   let (shown, running) = STATE.with_borrow(|state| (state.shown.clone(), state.running));
   let root = node(TAG_DIALOG, &column(Space::Md))?;
   // The footer holds only buttons and stays put while the body scrolls, so
   // Start/Stop is always in view; the status and bar lead the body.
   let footer = node(TAG_DIALOG, &row())?;

   let title = node(TAG_DIALOG, &line(
      if shown.title.is_empty() { "Idle" } else { &shown.title },
      TextStyle::Heading,
      None,
   ))?;
   root.insert(&title, None);
   let sub = node(TAG_DIALOG, &line(&shown.subtitle, TextStyle::Muted, None))?;
   root.insert(&sub, None);
   let bar_node = Node::create_progress(TAG_DIALOG, &bar(shown.progress)).ok();
   if let Some(bar_node) = &bar_node {
      root.insert(bar_node, None);
   }
   root.insert(&node(TAG_DIALOG, &Component::Divider)?, None);
   let actions = &footer;
   let toggle = node(TAG_TOGGLE, &toggle_look(running))?;
   actions.insert(&toggle, None);

   quests.sort_by_key(Quest::rank);
   let open = quests
      .iter()
      .filter(|quest| !quest.enrolled && !quest.completed && !quest.expired)
      .count();
   root.insert(
      &node(TAG_DIALOG, &line(
         &format!("Quests ({} total, {open} not accepted)", quests.len()),
         TextStyle::Label,
         None,
      ))?,
      None,
   );
   let select_all = if open > 0 {
      let select_all = Node::create_checkbox(TAG_SELECT_ALL, &Checkbox {
         label:   "Select All Quests".to_owned(),
         checked: false,
      })
      .map_err(|err| format!("{err:?}"))?;
      root.insert(&select_all, None);
      Some(select_all)
   } else {
      None
   };

   let list = node(TAG_DIALOG, &Component::Scroll(Scroll {
      max_height: Some(360),
      columns:    1,
   }))?;
   let inner = node(TAG_DIALOG, &column(Space::Sm))?;
   let mut boxes = Vec::new();
   if quests.is_empty() {
      inner.insert(&node(TAG_DIALOG, &line("No quests", TextStyle::Muted, None))?, None);
   }
   for quest in &quests {
      let entry = node(TAG_DIALOG, &row())?;
      if !quest.enrolled && !quest.completed && !quest.expired {
         let tag = TAG_QUEST_BASE + u32::try_from(boxes.len()).unwrap_or(0);
         let checkbox = Node::create_checkbox(tag, &Checkbox {
            label:   quest.title(),
            checked: false,
         })
         .map_err(|err| format!("{err:?}"))?;
         entry.insert(&checkbox, None);
         boxes.push((checkbox, quest.id.clone(), quest.title(), false));
      } else {
         entry.insert(&node(TAG_DIALOG, &line(&quest.title(), TextStyle::Body, None))?, None);
      }
      let color = match quest.rank() {
         0 => Some(0x00a8_fc),
         2 => Some(0x0057_f287),
         3 => Some(0x00fe_e75c),
         4 => Some(0x0080_848e),
         _ => None,
      };
      entry.insert(&node(TAG_DIALOG, &line(&quest.state(), TextStyle::Muted, color))?, None);
      inner.insert(&entry, None);
   }
   list.insert(&inner, None);
   root.insert(&list, None);

   if open > 0 {
      actions.insert(&button(TAG_ACCEPT, "Accept Selected", ButtonStyle::Primary)?, None);
   }
   for (tag, label) in [
      (TAG_REFRESH, "Refresh"),
      (TAG_DIAG, "Diagnostics"),
      (TAG_GITHUB, "GitHub"),
      (TAG_CANCEL, "Close"),
   ] {
      actions.insert(&button(tag, label, ButtonStyle::Secondary)?, None);
   }
   let mounted = open_dialog(
      &Dialog {
         title:    "Discord-QuestClaim".to_owned(),
         subtitle: Some("By Nattapat2871 · Ctrl+Shift+Q".to_owned()),
         size:     DialogSize::Large,
      },
      &root,
      Some(&footer),
   )
   .map_err(|err| format!("{err:?}"))?;
   Ok(Control {
      _mounted: mounted,
      title,
      sub,
      bar: bar_node,
      toggle,
      select_all,
      boxes,
   })
}

fn set_checkbox(node: &Node, label: &str, checked: bool) {
   let _ = node.update_checkbox(&Checkbox {
      label: label.to_owned(),
      checked,
   });
}

fn sync_toggle() {
   STATE.with_borrow(|state| {
      if let Some(control) = &state.dialog {
         let _ = control.toggle.update(&toggle_look(state.running));
      }
   });
}

async fn accept_selected() {
   let selected = STATE.with_borrow(|state| {
      state.dialog.as_ref().map(|dialog| {
         dialog
            .boxes
            .iter()
            .filter(|entry| entry.3)
            .map(|entry| entry.1.clone())
            .collect::<Vec<_>>()
      })
   });
   let Some(selected) = selected else {
      return;
   };
   if selected.is_empty() {
      toast("Please select at least 1 quest to accept!");
      return;
   }
   toast(&format!("Accepting {} quest(s)...", selected.len()));
   for id in selected {
      enroll(&id).await;
      sleep(500).await;
   }
   open_control().await;
}

async fn enroll(id: &str) -> bool {
   match post(format!("/quests/{id}/enroll"), r#"{"location":2}"#.to_owned()).await {
      Ok(_) => {
         log(&format!("Successfully accepted quest ID: {id}"));
         true
      },
      Err((_, message)) => {
         warn(&format!("Failed to accept quest ID {id}: {message}"));
         toast(&format!("Failed to accept quest: {message}"));
         false
      },
   }
}

// ------------------------------------------------------------------ logic

fn start() {
   let generation = STATE.with_borrow_mut(|state| {
      if state.running {
         return None;
      }
      if state.panel.is_none() && switch(KEY_PANEL, false) {
         state.panel = add_user_panel(None).ok();
      }
      state.running = true;
      state.generation += 1;
      Some(state.generation)
   });
   if let Some(generation) = generation {
      log("Initializing...");
      status("Initializing...", "Waiting...", None);
      sync_toggle();
      defer(TAG_LOOP, generation);
   }
}

/// The script's `terminateScript`.
fn stop() {
   let was = STATE.with_borrow_mut(|state| {
      let was = state.running;
      state.running = false;
      state.generation += 1;
      state.panel = None;
      state.skipped.clear();
      was
   });
   if was {
      log("Script terminated safely.");
   }
   status("Stopped", "Press Start to run again.", None);
   sync_toggle();
}

/// The script's `scanAndRun`.
async fn scan_and_run(generation: u64) {
   while alive(generation) {
      let quests = match fetch_quests().await {
         Ok(quests) => quests,
         Err(err) => {
            warn(&format!("Could not load quests: {err}"));
            status("Connection Issue", "Retrying in 5s...", None);
            sleep(5000).await;
            continue;
         },
      };
      let now_ms = now();
      let skipped = STATE.with_borrow_mut(|state| {
         state.skipped.retain(|_, until| *until > now_ms);
         state.skipped.clone()
      });
      let open = |quest: &&Quest| !quest.completed && !quest.expired;
      let available = quests
         .iter()
         .filter(open)
         .filter(|quest| quest.enrolled && !skipped.contains_key(&quest.id))
         .collect::<Vec<_>>();
      let cooling = quests
         .iter()
         .filter(open)
         .any(|quest| quest.enrolled && skipped.contains_key(&quest.id));
      let unenrolled = quests.iter().filter(open).filter(|quest| !quest.enrolled).count();

      if !available.is_empty() {
         status("Scanning for quests...", "", None);
         for quest in available {
            if !alive(generation) {
               break;
            }
            if quest.target.saturating_sub(quest.progress) == 0 {
               continue;
            }
            run_quest(quest, generation).await;
         }
         sleep(2000).await;
      } else if unenrolled > 0 || cooling {
         let subtitle = if unenrolled > 0 {
            "Unaccepted quests available! Press Accept or accept manually."
         } else {
            "Some quests failed; retrying them in a few minutes."
         };
         status("Idle", subtitle, None);
         sleep(3000).await;
      } else {
         success("All quests finished! Please claim your rewards manually.");
         status("All quests finished!", "Please claim your rewards manually.", None);
         sleep(15_000).await;
         if alive(generation) {
            stop();
         }
         return;
      }
   }
}

fn skip(id: &str) {
   STATE.with_borrow_mut(|state| {
      state.skipped.insert(id.to_owned(), now() + SKIP_MS);
   });
}

/// The script's `executeQuestBypass`.
async fn run_quest(quest: &Quest, generation: u64) {
   log(&format!(
      "Processing: [{}] {} / {} ({})",
      quest.task.icon(),
      quest.app_name,
      quest.name,
      quest.task.key()
   ));
   match quest.task {
      Task::WatchVideo | Task::WatchVideoOnMobile => watch_video(quest, generation).await,
      Task::PlayActivity => play_activity(quest, generation).await,
      Task::PlayOnDesktop | Task::StreamOnDesktop => {
         if switch(KEY_REAL_ONLY, false) {
            monitor_real(quest, generation).await;
         } else {
            heartbeat_desktop(quest, generation).await;
         }
      },
   }
}

/// The script's `emulateVideoWatch`.
async fn watch_video(quest: &Quest, generation: u64) {
   let target = quest.target;
   let mut current = quest.progress;
   status(
      &format!("Watching: {}", quest.app_name),
      &format!("Progress: {current}/{target}"),
      Some((current, target)),
   );
   while current < target && alive(generation) {
      let step = target.min(current + 15);
      let jitter = (now() % 2000) as f64 / 1000.0;
      let body = format!(r#"{{"timestamp":{}}}"#, step as f64 + jitter);
      match post(format!("/quests/{}/video-progress", quest.id), body).await {
         Ok(_) => {
            current = step;
            show_progress(&quest.app_name, current, target, "Watching Video");
            log(&format!("Video Sync: {current}/{target}"));
            sleep(10_000).await;
         },
         Err((code, message)) => {
            warn(&format!("Video Network Issue: Status {code} - {message}"));
            status("Connection Issue", "Retrying in 5s...", Some((current, target)));
            sleep(5000).await;
         },
      }
   }
   if alive(generation) {
      success(&format!("Quest finished processing: {}", quest.app_name));
   }
}

/// Seconds of progress for `task` in a heartbeat reply.
fn beat_progress(reply: &Value, task: Task) -> Option<u64> {
   number(reply, &["progress", task.key(), "value"])
      .or_else(|| number(reply, &["stream_progress_seconds"]))
      .or_else(|| number(reply, &["user_status", "progress", task.key(), "value"]))
      .or_else(|| number(reply, &["user_status", "stream_progress_seconds"]))
      .map(|seconds| seconds.max(0.0) as u64)
}

/// The first DM channel, as the script's `getSortedPrivateChannels()[0]`.
async fn dm_channel() -> Option<String> {
   let response = get("/users/@me/channels".to_owned()).await.ok()?;
   if !(200..300).contains(&response.status) {
      return None;
   }
   Value::parse(&response.body)?
      .items()
      .iter()
      .find_map(|channel| text(channel, &["id"]))
}

/// The first DM channel, else the first voice channel of a server, as the
/// script's `getSortedPrivateChannels()[0] ?? GuildChannelStore VOCAL[0]`.
async fn activity_channel() -> Option<String> {
   if let Some(dm) = dm_channel().await {
      return Some(dm);
   }
   let response = get("/users/@me/guilds".to_owned()).await.ok()?;
   let guilds = Value::parse(&response.body)?.items();
   for guild in guilds.iter().take(10) {
      let Some(id) = text(guild, &["id"]) else {
         continue;
      };
      let Ok(response) = get(format!("/guilds/{id}/channels")).await else {
         continue;
      };
      let voice = Value::parse(&response.body).and_then(|channels| {
         channels.items().iter().find_map(|channel| {
            (number(channel, &["type"]) == Some(2.0)).then(|| text(channel, &["id"]))?
         })
      });
      if voice.is_some() {
         return voice;
      }
   }
   None
}

/// Sends heartbeats with `body` until the server's count reaches the target,
/// counting up once a second in between as the script's real-time tick did.
/// Gives up when the count stays at 0 for more than 4 beats.
async fn heartbeat_loop(
   quest: &Quest,
   generation: u64,
   label: &str,
   body: impl Fn(bool) -> String,
) -> bool {
   let target = quest.target;
   let mut shown = quest.progress;
   let mut stalled = 0;
   let mut last_minute = u64::MAX;
   show_progress(&quest.app_name, shown, target, label);
   while alive(generation) {
      match post(format!("/quests/{}/heartbeat", quest.id), body(false)).await {
         Ok(reply) => {
            let server = beat_progress(&reply, quest.task).unwrap_or(0);
            if server == 0 {
               stalled += 1;
               if stalled > 4 {
                  warn("Fatal: Server is rejecting the heartbeat. Progress stuck at 0%. Aborting to save time.");
                  status("Failed", &format!("Server rejected {}", quest.app_name), None);
                  skip(&quest.id);
                  return false;
               }
            } else {
               stalled = 0;
            }
            shown = server;
            log(&format!("Server Sync: {server}/{target} seconds"));
            if server >= target {
               let _ = post(format!("/quests/{}/heartbeat", quest.id), body(true)).await;
               return true;
            }
         },
         Err((code, message)) => {
            warn(&format!("Heartbeat issue: Status {code} - {message}"));
            if (400..500).contains(&code) && code != 429 {
               status("Failed", &message, None);
               skip(&quest.id);
               return false;
            }
         },
      }
      for _ in 0..HEARTBEAT_MS / 1000 {
         if !alive(generation) {
            return false;
         }
         shown = (shown + 1).min(target);
         show_progress(&quest.app_name, shown, target, label);
         let minutes = target.saturating_sub(shown) / 60;
         if minutes != last_minute && minutes > 0 {
            log(&format!("{minutes} minute remaining."));
            last_minute = minutes;
         }
         sleep(1000).await;
      }
   }
   false
}

/// The script's `emulateDesktopGame` and `emulateStreaming`, as heartbeats.
async fn heartbeat_desktop(quest: &Quest, generation: u64) {
   let Some(app) = quest.app_id.clone() else {
      warn(&format!(
         "Fatal Error: Could not find strict Application ID for \"{}\". Discord will not count the time. Skipping quest.",
         quest.app_name
      ));
      status("Failed to start", &format!("Missing Game ID for {}", quest.app_name), None);
      skip(&quest.id);
      sleep(5000).await;
      return;
   };
   let done = if quest.task == Task::StreamOnDesktop {
      let Some(channel) = dm_channel().await else {
         warn("Stream quests need a DM channel for the stream key.");
         skip(&quest.id);
         return;
      };
      log(&format!("Emulating stream for \"{}\" (App ID: {app})...", quest.app_name));
      heartbeat_loop(quest, generation, "Doing Quest", |terminal| {
         format!(r#"{{"stream_key":"call:{channel}:1","terminal":{terminal}}}"#)
      })
      .await
   } else {
      log(&format!("Emulating game \"{}\" (App ID: {app})...", quest.app_name));
      heartbeat_loop(quest, generation, "Doing Quest", |terminal| {
         format!(r#"{{"application_id":"{app}","terminal":{terminal}}}"#)
      })
      .await
   };
   if done {
      success(&format!("Quest finished processing: {}", quest.app_name));
   }
}

/// The script's `emulateActivity`.
async fn play_activity(quest: &Quest, generation: u64) {
   let Some(channel) = activity_channel().await else {
      warn("Activity emulation requires an active voice channel.");
      skip(&quest.id);
      return;
   };
   log(&format!("Emulating Activity: {}", quest.app_name));
   let done = heartbeat_loop(quest, generation, "Doing Activity", |terminal| {
      format!(r#"{{"stream_key":"call:{channel}:1","terminal":{terminal}}}"#)
   })
   .await;
   if done {
      success(&format!("Quest finished processing: {}", quest.app_name));
   }
}

/// The script's `monitorVesktopRealQuest`: no spoofing, just following the
/// progress a game or stream you really run earns.
async fn monitor_real(quest: &Quest, generation: u64) {
   let target = quest.target;
   let mut last = u64::MAX;
   let mut unchanged = 0;
   let action = if quest.task == Task::StreamOnDesktop {
      format!("Start a real stream of {}", quest.app_name)
   } else {
      format!("Start the real game {} with game activity on", quest.app_name)
   };
   while alive(generation) {
      let progress = match fetch_quests().await {
         Ok(quests) => {
            quests
               .into_iter()
               .find(|fresh| fresh.id == quest.id)
               .map_or(quest.progress, |fresh| fresh.progress)
         },
         Err(_) => last.min(target),
      };
      status(
         &format!("Real activity: {}", quest.app_name),
         &format!(
            "Real progress: {progress}/{target}s (Left: {})",
            mmss(target.saturating_sub(progress))
         ),
         Some((progress, target)),
      );
      if progress >= target {
         success(&format!("Quest completed with real activity: {}", quest.app_name));
         return;
      }
      if progress == last {
         unchanged += 1;
         if unchanged >= 8 {
            log(&format!("No progress for {}. {action}.", quest.app_name));
            status(&format!("Waiting for {}", quest.app_name), &action, None);
            return;
         }
      } else {
         log(&format!("Real progress: {progress}/{target} seconds"));
         unchanged = 0;
         last = progress;
      }
      sleep(15_000).await;
   }
}

/// The script's `debugVesktop`, for Phoenix.
async fn diagnostics() {
   let quests = fetch_quests().await;
   let summary = match &quests {
      Ok(quests) => {
         quests
            .iter()
            .map(|quest| {
               format!(
                  "{} | {} | {}/{}s | enrolled={} completed={} expired={} app_id={}",
                  quest.title(),
                  quest.task.key(),
                  quest.progress,
                  quest.target,
                  quest.enrolled,
                  quest.completed,
                  quest.expired,
                  quest.app_id.as_deref().unwrap_or("none"),
               )
            })
            .collect::<Vec<_>>()
            .join("\n")
      },
      Err(err) => format!("could not load quests: {err}"),
   };
   let (running, skipped) = STATE.with_borrow(|state| (state.running, state.skipped.len()));
   let report = format!(
      "{PREFIX} diagnostics\nplatform: {:?}\nsunbird: {}\nuser: {}\nrunning: {running}\nskipped quests: {skipped}\nreal-activity-only: {}\nquests ({}):\n{summary}",
      running_on(),
      sunbird_version(),
      current_user().map_or_else(|| "none".to_owned(), |id| id.to_string()),
      switch(KEY_REAL_ONLY, false),
      quests.as_ref().map_or(0, Vec::len),
   );
   log_write(Level::Info, &report);
   copy(&report);
   toast("Diagnostics written to the plugin log and copied to the clipboard");
}

fn define_settings() {
   let button = |key: &str, title: &str, description: &str| {
      Spec {
         key:         key.to_owned(),
         title:       title.to_owned(),
         description: Some(description.to_owned()),
         kind:        Kind::Button(None),
      }
   };
   let toggle = |key: &str, title: &str, description: &str, default: bool| {
      Spec {
         key:         key.to_owned(),
         title:       title.to_owned(),
         description: Some(description.to_owned()),
         kind:        Kind::Switch(SwitchSpec {
            default,
            holds: None,
         }),
      }
   };
   settings::define(&[
      button(KEY_START, "Start", "Starts working through your accepted quests"),
      button(KEY_STOP, "Stop", "Stops the script, as nam.close() did"),
      button(KEY_ENROLL, "Open quest list", "All quests with their status, and accepting new ones (also the header button or Ctrl+Shift+Q)"),
      button(
         KEY_DIAGNOSTICS,
         "Diagnostics",
         "Logs and copies the client, account and quest state, as nam.debugVesktop() did",
      ),
      toggle(KEY_AUTOSTART, "Start on launch", "Starts the script when Discord opens", true),
      toggle(
         KEY_REAL_ONLY,
         "Real activity only",
         "Play and stream quests wait for a game or stream you really run instead of sending heartbeats",
         false,
      ),
      toggle(KEY_NOTIFY, "Notify", "Shows a notification when a quest finishes", true),
      toggle(
         KEY_PANEL,
         "Status panel",
         "Also shows progress above your account row while running (drawn without a card on some builds)",
         false,
      ),
   ]);
}

struct QuestClaim;

#[sunbird_sdk::plugin(
   grants: [discord_write],
   description: "Completes accepted Discord quests (video, play, stream, activity) and accepts new ones",
   version: "6.10.0",
   author: "Nattapat2871",
   warning: "Automating quests breaks Discord's Terms of Service and can get your account restricted. Use at your own risk.",
   enabled: false,
)]
impl Plugin for QuestClaim {
   async fn init() -> Result<(), String> {
      define_settings();
      mount_entry_points();
      status("Idle", "Press Start or open the quest list.", None);
      log("By Nattapat2871 (v6.10 - Sunbird/Phoenix port)");
      if switch(KEY_AUTOSTART, true) {
         start();
      }
      Ok(())
   }

   async fn deferred(tag: u32, id: u64) {
      if tag == TAG_LOOP {
         scan_and_run(id).await;
      }
   }

   async fn setting_pressed(key: String) {
      match key.as_str() {
         KEY_START => {
            if STATE.with_borrow(|state| state.running) {
               toast("Already running");
            } else {
               start();
               toast("Quest Claim started");
            }
         },
         KEY_STOP => {
            stop();
            toast("Quest Claim stopped");
         },
         KEY_ENROLL => open_control().await,
         KEY_DIAGNOSTICS => diagnostics().await,
         _ => {},
      }
   }

   async fn ui_event(tag: u32, event: Event, _place: Place) {
      match (tag, event) {
         (TAG_HEADER | TAG_SHORTCUT | TAG_PANEL_ENROLL | TAG_REFRESH, Event::Press) => {
            open_control().await;
         },
         (TAG_PANEL_GITHUB | TAG_GITHUB, Event::Press) => {
            if open_url(GITHUB).is_err() {
               copy(GITHUB);
               toast("GitHub link copied");
            }
         },
         (TAG_PANEL_CLOSE, Event::Press) => stop(),
         (TAG_TOGGLE, Event::Press) => {
            if STATE.with_borrow(|state| state.running) {
               stop();
            } else {
               start();
            }
         },
         (TAG_DIAG, Event::Press) => diagnostics().await,
         (TAG_CANCEL, Event::Press) | (TAG_DIALOG, Event::Dismissed) => {
            STATE.with_borrow_mut(|state| state.dialog = None);
         },
         (TAG_ACCEPT, Event::Press) => accept_selected().await,
         (TAG_SELECT_ALL, Event::Toggled(on)) => {
            STATE.with_borrow_mut(|state| {
               if let Some(dialog) = &mut state.dialog {
                  for entry in &mut dialog.boxes {
                     entry.3 = on;
                     set_checkbox(&entry.0, &entry.2, on);
                  }
               }
            });
         },
         (tag, Event::Toggled(on)) if tag >= TAG_QUEST_BASE => {
            let index = (tag - TAG_QUEST_BASE) as usize;
            STATE.with_borrow_mut(|state| {
               if let Some(dialog) = &mut state.dialog {
                  if let Some(entry) = dialog.boxes.get_mut(index) {
                     entry.3 = on;
                  }
                  let all = dialog.boxes.iter().all(|entry| entry.3);
                  if let Some(select_all) = &dialog.select_all {
                     set_checkbox(select_all, "Select All Quests", all);
                  }
               }
            });
         },
         _ => {},
      }
   }
}
