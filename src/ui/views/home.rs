//! Home view: choose a format and a part, then generate the script, the
//! questions and the audio, in one go or one piece at a time.
//!
//! The view uses one `HomeState` signal, provided by the `Navbar` layout so
//! that a visit to the exam page keeps the part and its running steps (they
//! are `spawn_forever` tasks; a `run` counter drops late results of a
//! cancelled or superseded run). Every server call goes through
//! `crate::application`; every rule check is already done by the domain, the
//! view only displays issues. The one-click pipeline runs in the browser by
//! chaining the same server functions the individual buttons use: the script
//! first, then the questions and the recording side by side.
//!
//! The topic, script, questions and download-name summary come from the
//! page's text provider (`TextProviderPicker`; none chosen: the server's
//! `TEXT_PROVIDER`), taken before each call awaits and fixed while anything
//! runs. Recordings always use Gemini voices.
//!
//! Speakers get their voices here, from the catalogue `Navbar` loads: the
//! domain's `assign_voices` runs whenever the line-up changes, and the server
//! assigns the same way when a recording starts and sends the line-up back,
//! kept as `recorded_for` beside the recording. What a speaker edit makes out
//! of date is derived, never flagged: the script against its `written_for`
//! ("Rewrite" or "Keep"), the recording against `recorded_for`.

use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use super::navbar::DebugInfoBox;
use crate::application::audio::{audio_url, start_part_audio};
use crate::application::passages::generate_passage;
use crate::application::tasks::generate_task;
use crate::application::topics::suggest_topic;
use crate::domain::{
    AudioRequest, AudioTrack, FormatId, Line, Passage, PassageRequest, SpeakerConfig, Task,
    TaskRequest, TextProvider, ValidationIssue, VoiceChoice, assign_voices, has_errors,
    speaker_change, validate_passage, validate_task,
};
use crate::export::naming::test_type;
use crate::export::{docx, markdown};
use crate::ui::components::audio_player::AudioPlayerSection;
use crate::ui::components::auto_download::AutoDownloadToggle;
use crate::ui::components::issue_list::IssueList;
use crate::ui::components::loading_popup::LoadingPopup;
use crate::ui::components::script_editor::{ScriptEdit, ScriptEditor};
use crate::ui::components::speaker_modal::{SpeakerCards, SpeakerEditModal};
use crate::ui::components::task_editor::TaskEditModal;
use crate::ui::components::text_provider::TextProviderPicker;
use crate::ui::components::voices::{
    VoiceCatalogueCtx, speaker_warnings, voices_of_others, with_choice,
};
use crate::ui::jobs::{PART_AUDIO_DEADLINE_MS, PART_AUDIO_POLL_MS, wait_for_job};
use crate::ui::naming::{Content, DraftNaming, NameRequest, download, prefetch};
use crate::ui::prefs;

#[derive(Clone)]
pub struct HomeState {
    pub format: FormatId,
    pub part: u8,
    pub topic: String,
    pub topic_error: Option<String>,
    pub is_generating_topic: bool,
    /// New scripts are expressive (`PassageRequest::expressive`); on by default.
    pub expressive: bool,
    /// Who writes the text (topic, script, questions, download-name
    /// summary); `None` follows the server's `TEXT_PROVIDER`. Not saved.
    pub text_provider: Option<TextProvider>,

    /// The line-up once it differs from the part's defaults (an edit, or
    /// voices assigned); empty means the defaults. See `effective_speakers`.
    pub custom_speakers: Vec<SpeakerConfig>,
    pub show_speakers: bool,
    pub editing_speaker_idx: Option<usize>,

    /// Bumped whenever results are reset or a run is cancelled. A running
    /// pipeline compares against it before every write, so late results of a
    /// superseded run are dropped instead of overwriting the new ones.
    pub run: u32,
    /// Why the one-click pipeline stopped early, shown above the results.
    pub pipeline_note: Option<String>,

    pub is_generating_script: bool,
    pub script_error: Option<String>,
    pub passage: Option<Passage>,
    pub passage_issues: Vec<ValidationIssue>,
    /// The open script editor and what the teacher typed in it. While it is
    /// open nothing that reads the script runs.
    pub script_edit: Option<ScriptEdit>,

    pub is_generating_tasks: bool,
    pub tasks_error: Option<String>,
    pub tasks: Vec<Task>,
    pub task_issues: Vec<ValidationIssue>,
    /// The question block whose editor is open.
    pub editing_task: Option<usize>,

    pub is_generating_audio: bool,
    pub audio_error: Option<String>,
    /// A recording job started on the server whose result is not here yet
    /// (still running, timed out or cancelled locally); "Check again" fetches it.
    pub audio_job_id: Option<String>,
    /// The finished recording: the server streams it at `audio_url`.
    pub audio: Option<AudioTrack>,
    /// The line-up, voices included, the recording was made with (sent back
    /// by `start_part_audio`). The recording is stale while the speakers
    /// sound different from it (`speaker_change(..).recording`).
    pub recorded_for: Vec<SpeakerConfig>,
    /// The turns the recording read. It is stale once the script's turns
    /// differ (an edited script).
    pub recorded_lines: Vec<Line>,

    /// How this part's downloads are named (`ui::naming`).
    pub naming: DraftNaming,
}

impl AsRef<DraftNaming> for HomeState {
    fn as_ref(&self) -> &DraftNaming {
        &self.naming
    }
}

impl AsMut<DraftNaming> for HomeState {
    fn as_mut(&mut self) -> &mut DraftNaming {
        &mut self.naming
    }
}

impl Default for HomeState {
    fn default() -> Self {
        Self::for_format(FormatId::HsgNational)
    }
}

impl HomeState {
    fn for_format(format: FormatId) -> Self {
        Self {
            format,
            part: 1,
            topic: String::new(),
            topic_error: None,
            is_generating_topic: false,
            expressive: true,
            text_provider: None,
            custom_speakers: Vec::new(),
            show_speakers: false,
            editing_speaker_idx: None,
            run: 0,
            pipeline_note: None,
            is_generating_script: false,
            script_error: None,
            passage: None,
            passage_issues: Vec::new(),
            script_edit: None,
            is_generating_tasks: false,
            tasks_error: None,
            tasks: Vec::new(),
            task_issues: Vec::new(),
            editing_task: None,
            is_generating_audio: false,
            audio_error: None,
            audio_job_id: None,
            audio: None,
            recorded_for: Vec::new(),
            recorded_lines: Vec::new(),
            naming: DraftNaming::default(),
        }
    }

    /// A fresh state for another format that still supersedes runs in flight
    /// and keeps the teacher's choice of expressive scripts and of who writes
    /// the text.
    fn switch_format(&self, format: FormatId) -> Self {
        Self {
            run: self.run + 1,
            expressive: self.expressive,
            text_provider: self.text_provider,
            ..Self::for_format(format)
        }
    }

    /// Everything derived from the current part, kept; the rest cleared.
    /// Also supersedes any run still in flight.
    fn reset_results(&mut self) {
        self.run += 1;
        self.pipeline_note = None;
        self.is_generating_script = false;
        self.script_error = None;
        self.passage = None;
        self.passage_issues.clear();
        self.script_edit = None;
        self.is_generating_tasks = false;
        self.tasks_error = None;
        self.tasks.clear();
        self.task_issues.clear();
        self.editing_task = None;
        self.is_generating_audio = false;
        self.audio_error = None;
        self.audio_job_id = None;
        self.audio = None;
        self.recorded_for.clear();
        self.recorded_lines.clear();
        self.naming.new_draft();
    }

    /// Starts a script regeneration run without wiping existing results until
    /// the new script actually arrives.
    fn prepare_script_run(&mut self) {
        self.run += 1;
        self.pipeline_note = None;
        self.script_error = None;
        self.script_edit = None;
        self.editing_task = None;
    }

    /// The questions' issues against the script, after it was edited or a
    /// block was.
    fn revalidate_tasks(&mut self) {
        self.task_issues = self
            .tasks
            .iter()
            .flat_map(|t| validate_task(t, self.passage.as_ref()))
            .collect();
    }

    /// A recording exists and the script's turns are no longer the ones it
    /// read (the script was edited).
    fn recording_script_stale(&self) -> bool {
        self.audio.is_some()
            && !self.recorded_lines.is_empty()
            && self
                .passage
                .as_ref()
                .is_some_and(|p| p.lines != self.recorded_lines)
    }

    /// Nothing that reads the script may start: a step runs or the script
    /// editor is open.
    fn locked(&self) -> bool {
        self.is_busy() || self.script_edit.is_some()
    }

    /// The questions may be edited: nothing is writing them or the script.
    fn may_edit_tasks(&self) -> bool {
        !(self.is_generating_topic || self.is_generating_script || self.is_generating_tasks)
    }

    /// The script's issues against the current speakers: after a speaker
    /// edit, or a script kept for new speakers.
    fn revalidate_passage(&mut self) {
        let speakers = effective_speakers(self);
        let format = self.format.format();
        if let (Some(passage), Some(spec)) = (&self.passage, format.part(self.part)) {
            self.passage_issues = validate_passage(passage, spec, &speakers);
        }
    }

    /// A recording exists and its speakers no longer sound like the
    /// current ones.
    fn recording_stale(&self) -> bool {
        self.audio.is_some()
            && speaker_change(&self.recorded_for, &effective_speakers(self)).recording
    }

    fn is_busy(&self) -> bool {
        self.is_generating_topic
            || self.is_generating_script
            || self.is_generating_tasks
            || self.is_generating_audio
    }

    fn task_count(&self) -> usize {
        self.format
            .format()
            .part(self.part)
            .map(|p| p.tasks.len())
            .unwrap_or(0)
    }

    /// What the single progress popup says while something is running.
    fn busy_message(&self) -> Option<(String, String)> {
        let (message, detail) = if self.is_generating_script {
            (
                "Writing the script...".to_string(),
                "Usually 30-60 seconds".to_string(),
            )
        } else if self.is_generating_tasks && self.is_generating_audio {
            (
                format!(
                    "Writing questions ({} of {}) and recording the audio...",
                    self.tasks.len(),
                    self.task_count()
                ),
                "Two to ten minutes; the script is already readable below".to_string(),
            )
        } else if self.is_generating_tasks {
            (
                format!(
                    "Writing the questions ({} of {})...",
                    self.tasks.len(),
                    self.task_count()
                ),
                "One block at a time; each takes 20-40 seconds".to_string(),
            )
        } else if self.is_generating_audio {
            (
                "Recording the audio...".to_string(),
                "Two to five minutes; up to ten with three voices".to_string(),
            )
        } else if self.is_generating_topic {
            (
                "Suggesting a topic...".to_string(),
                "A few seconds".to_string(),
            )
        } else {
            return None;
        };
        Some((message, detail))
    }

    /// Stops listening to whatever is running. Work already started on the
    /// server is not interrupted; a recording keeps its job id for "Check again".
    fn cancel(&mut self) {
        self.run += 1;
        if self.is_generating_topic {
            self.is_generating_topic = false;
            self.topic_error = Some("Cancelled".into());
        }
        if self.is_generating_script {
            self.is_generating_script = false;
            self.script_error = Some("Cancelled".into());
        }
        if self.is_generating_tasks {
            self.is_generating_tasks = false;
            self.tasks_error = Some("Cancelled".into());
        }
        if self.is_generating_audio {
            self.is_generating_audio = false;
            self.audio_error = Some(if self.audio_job_id.is_some() && self.audio.is_none() {
                "Cancelled here; the recording keeps running on the server. Use \"Check again\" to fetch it.".into()
            } else {
                "Cancelled".into()
            });
        }
    }
}

/// The speakers of the chosen part: the edited line-up, or the defaults.
fn effective_speakers(state: &HomeState) -> Vec<SpeakerConfig> {
    if !state.custom_speakers.is_empty() {
        return state.custom_speakers.clone();
    }
    state
        .format
        .format()
        .part(state.part)
        .map(|p| p.default_speakers.clone())
        .unwrap_or_default()
}

/// Replaces the line-up after an edit; a speaker left on `Auto` gets its
/// voice from the assignment effect in `Home`. The script's issues follow
/// the new line-up; nothing is flagged (see `recording_stale`).
fn set_speakers(mut state: Signal<HomeState>, speakers: Vec<SpeakerConfig>) {
    let mut s = state.write();
    s.custom_speakers = speakers;
    s.editing_speaker_idx = None;
    s.revalidate_passage();
}

/// Applies the script editor's text (`ScriptEdit::apply`): the edited script
/// replaces the passage, the script's and the questions' issues follow it,
/// and the downloads get a new name. A recording that read the old turns is
/// then out of date (`recording_script_stale`); nothing is flagged.
fn apply_script_edit(mut state: Signal<HomeState>, speakers: Vec<SpeakerConfig>) {
    if state.peek().is_busy() {
        return;
    }
    let labels: Vec<String> = speakers.iter().map(|s| s.label.clone()).collect();
    let outcome = {
        let s = state.peek();
        let Some(edit) = s.script_edit.as_ref() else {
            return;
        };
        edit.apply(s.passage.as_ref(), &labels)
    };
    let mut s = state.write();
    match outcome {
        Ok(None) => s.script_edit = None,
        Ok(Some(passage)) => {
            s.passage = Some(passage);
            s.script_edit = None;
            s.revalidate_passage();
            s.revalidate_tasks();
            if !has_errors(&s.passage_issues) {
                s.pipeline_note = None;
            }
            s.naming.new_draft();
        }
        Err(error) => {
            if let Some(edit) = s.script_edit.as_mut() {
                edit.error = Some(error);
            }
        }
    }
}

/// Puts an edited question block in place of block `index`, unless that block
/// is gone or another meanwhile, or nothing changed.
fn apply_task_edit(mut state: Signal<HomeState>, index: usize, edited: Task) {
    let mut s = state.write();
    s.editing_task = None;
    let changed = s
        .tasks
        .get(index)
        .is_some_and(|task| task.spec == edited.spec && *task != edited);
    if changed {
        s.tasks[index] = edited;
        s.revalidate_tasks();
        s.naming.new_draft();
    }
}

/// Starts recording the script with the current speakers; `fresh` asks for
/// a new take that reuses nothing read before.
fn start_audio(
    mut state: Signal<HomeState>,
    catalogue: VoiceCatalogueCtx,
    speakers: Vec<SpeakerConfig>,
    fresh: bool,
) {
    let Some(passage) = state.peek().passage.clone() else {
        return;
    };
    if !catalogue.is_ready() {
        return;
    }
    let request = AudioRequest {
        passage,
        speakers,
        fresh,
    };
    if let Err(e) = request.validate() {
        state.write().audio_error = Some(e.to_string());
        return;
    }
    let run = state.peek().run;
    spawn_forever(run_audio(state, run, request));
}

#[component]
pub fn Home() -> Element {
    let mut state = use_context::<Signal<HomeState>>();
    let catalogue = use_context::<VoiceCatalogueCtx>();

    let speakers = use_memo(move || effective_speakers(&state()));

    // Every speaker gets a voice as soon as the catalogue is here, and again
    // whenever the line-up changes (format, part, an edit). Assigning twice
    // changes nothing, so the state is written only when a voice changed;
    // results are never touched.
    use_effect(move || {
        let Some(voices) = catalogue.voices() else {
            return;
        };
        let current = speakers();
        let assigned = assign_voices(&current, &voices, &[]).speakers;
        if assigned != current {
            state.write().custom_speakers = assigned;
        }
    });

    let exam_format = state().format.format();
    let part_spec = exam_format.part(state().part).cloned();

    let handle_generate_topic = move |_| {
        state.write().topic_error = None;
        state.write().is_generating_topic = true;
        let (format, part, run, provider) = (
            state().format,
            state().part,
            state().run,
            state().text_provider,
        );
        spawn_forever(async move {
            let outcome = suggest_topic(format, part, String::new(), None, provider).await;
            if !still_current(state, run) {
                return;
            }
            let mut s = state.write();
            match outcome {
                Ok(topic) => s.topic = topic,
                Err(e) => s.topic_error = Some(format!("Could not suggest a topic: {e}")),
            }
            s.is_generating_topic = false;
        });
    };

    let handle_generate_script = move |_| {
        let request = match build_script_request(&state(), speakers()) {
            Ok(request) => request,
            Err(message) => {
                state.write().script_error = Some(message);
                return;
            }
        };
        state.write().prepare_script_run();
        let run = state().run;
        spawn_forever(async move {
            run_script(state, run, request).await;
        });
    };

    let handle_generate_tasks = move |_| {
        let Some(passage) = state().passage.clone() else {
            return;
        };
        let (format, part, run) = (state().format, state().part, state().run);
        spawn_forever(run_tasks(state, run, format, part, passage, speakers()));
    };

    let handle_generate_audio = move |_| start_audio(state, catalogue, speakers(), false);
    let handle_new_take = move |_| start_audio(state, catalogue, speakers(), true);

    // After a speaker edit: write the script again for the new speakers,
    // and its questions too if there were any.
    let handle_rewrite = move |_| {
        let with_questions = !state().tasks.is_empty();
        let request = match build_script_request(&state(), speakers()) {
            Ok(request) => request,
            Err(message) => {
                state.write().script_error = Some(message);
                return;
            }
        };
        state.write().prepare_script_run();
        let run = state().run;
        let (format, part) = (request.format, request.part);
        let current_speakers = request.speakers.clone();
        spawn_forever(async move {
            let Some(passage) = run_script(state, run, request).await else {
                return;
            };
            if with_questions && !has_errors(&state.peek().passage_issues) {
                run_tasks(state, run, format, part, passage, current_speakers).await;
            }
        });
    };

    // "Keep this script": the script stands for the edited speakers.
    let handle_keep_script = move |_| {
        let current = speakers();
        let mut s = state.write();
        if let Some(passage) = s.passage.take() {
            s.passage = Some(passage.for_speakers(&current));
        }
        s.revalidate_passage();
    };

    let handle_check_audio = move |_| {
        let Some(job_id) = state().audio_job_id.clone() else {
            return;
        };
        state.write().audio_error = None;
        let run = state().run;
        spawn_forever(fetch_audio(state, run, job_id));
    };

    // The one-click pipeline: script, then questions and recording side by side.
    let handle_generate_all = move |_| {
        let request = match build_script_request(&state(), speakers()) {
            Ok(request) => request,
            Err(message) => {
                state.write().script_error = Some(message);
                return;
            }
        };
        state.write().prepare_script_run();
        let run = state().run;
        let (format, part) = (request.format, request.part);
        let current_speakers = request.speakers.clone();
        spawn_forever(async move {
            let Some(passage) = run_script(state, run, request).await else {
                return;
            };
            let script_ok = !has_errors(&state.peek().passage_issues);
            if !script_ok {
                state.write().pipeline_note =
                    Some("The script has errors; fix or regenerate it before the questions and the audio.".into());
                return;
            }
            // The voices as they are now: the catalogue may have arrived
            // while the script was being written.
            let audio_request = AudioRequest {
                passage: passage.clone(),
                speakers: effective_speakers(&state.peek()),
                fresh: false,
            };
            let audio_request = match audio_request.validate() {
                Ok(()) => Some(audio_request),
                Err(e) => {
                    state.write().audio_error = Some(e.to_string());
                    None
                }
            };
            let tasks = run_tasks(state, run, format, part, passage, current_speakers);
            match audio_request {
                Some(audio_request) => {
                    futures_util::future::join(tasks, run_audio(state, run, audio_request)).await;
                }
                None => tasks.await,
            }
        });
    };

    rsx! {
        document::Stylesheet { href: asset!("/assets/styling/generator.css") }

        div { class: "generator-container",
            div { class: "generator-header",
                h1 { "Listening Exam Generator" }
                p { "Script, questions, key, transcript and audio for one part, in one go or step by step." }
            }

            div { class: "generator-grid",
                // Column 1: format, part, topic
                div { class: "generator-panel",
                    h2 { class: "panel-header", "Exam part" }

                    div { class: "config-group",
                        label { class: "input-label", "Format:" }
                        div { class: "select-wrapper",
                            select {
                                class: "section-select",
                                value: "{state().format.key()}",
                                onchange: move |evt| {
                                    if let Some(format) = FormatId::from_key(&evt.value()) {
                                        let fresh = state().switch_format(format);
                                        state.set(fresh);
                                    }
                                },
                                for id in FormatId::ALL {
                                    option { value: "{id.key()}", selected: id == state().format, "{id.format().name}" }
                                }
                            }
                        }
                    }

                    div { class: "config-group",
                        label { class: "input-label", "Part:" }
                        div { class: "select-wrapper",
                            select {
                                class: "section-select",
                                value: "{state().part}",
                                onchange: move |evt| {
                                    if let Ok(number) = evt.value().parse::<u8>() {
                                        let mut s = state.write();
                                        s.part = number;
                                        s.topic.clear();
                                        s.custom_speakers.clear();
                                        s.editing_speaker_idx = None;
                                        s.reset_results();
                                    }
                                },
                                for part in exam_format.parts.iter() {
                                    option { value: "{part.number}", selected: part.number == state().part, "{part.title}: {part.passage.label()}" }
                                }
                            }
                        }
                    }

                    if let Some(spec) = part_spec.clone() {
                        div { class: "info-box",
                            p { class: "info-title", "{spec.title} - played {spec.playback.label()}" }
                            p { "{spec.brief}" }
                            p { "Length {spec.duration_label()}, questions {spec.first_item()} to {spec.last_item()}:" }
                            ul {
                                for task in spec.tasks.iter() {
                                    li { "{task.range_label()}: {task.kind.label()}" }
                                }
                            }
                        }
                    }

                    label { class: "input-label", "Topic or scenario:" }
                    div { class: "textarea-container",
                        textarea {
                            class: "input-textarea",
                            placeholder: "Example: A radio interview about how city councils are handling a heatwave.",
                            value: "{state().topic}",
                            oninput: move |evt| {
                                state.write().topic = evt.value();
                                state.write().topic_error = None;
                            },
                        }
                        button {
                            class: "auto-generate-button",
                            disabled: state().is_generating_topic,
                            onclick: handle_generate_topic,
                            title: "Suggest a topic for this part",
                            if state().is_generating_topic { "Suggesting..." } else { "Suggest a topic" }
                        }
                    }
                    if let Some(error) = state().topic_error.clone() {
                        div { class: "error-message", "{error}" }
                    }
                    label { class: "expressive-toggle",
                        input {
                            r#type: "checkbox",
                            checked: state().expressive,
                            disabled: state().is_busy(),
                            onchange: move |evt| state.write().expressive = evt.checked(),
                        }
                        " Expressive delivery (sighs, laughs)"
                    }
                    p { class: "muted", "New scripts may carry a few sighs, coughs, laughs and chuckles that the voices perform. Transcripts, questions and downloads show only the words." }
                    TextProviderPicker {
                        chosen: state().text_provider,
                        disabled: state().is_busy(),
                        onchange: move |provider| state.write().text_provider = Some(provider),
                    }
                    AutoDownloadToggle {}
                }

                // Column 2: speakers
                div { class: "generator-panel",
                    h2 { class: "panel-header", "Voices" }

                    div { class: "customize-section",
                        button {
                            class: "customize-toggle",
                            onclick: move |_| {
                                let current = state().show_speakers;
                                state.write().show_speakers = !current;
                            },
                            span { "Customize speakers" }
                            span { class: "toggle-icon", if state().show_speakers { "\u{25bc}" } else { "\u{25b6}" } }
                        }

                        if state().show_speakers {
                            SpeakerCards {
                                speakers: speakers(),
                                disabled: state().is_busy(),
                                warnings: part_spec
                                    .as_ref()
                                    .map(|spec| speaker_warnings(spec, &speakers()))
                                    .unwrap_or_default(),
                                onedit: move |idx| state.write().editing_speaker_idx = Some(idx),
                                onvoice: move |(idx, choice): (usize, VoiceChoice)| {
                                    let mut list = speakers();
                                    if let Some(speaker) = list.get_mut(idx) {
                                        *speaker = with_choice(speaker.clone(), choice);
                                    }
                                    set_speakers(state, list);
                                },
                            }
                        }

                        if let Some(error) = catalogue.error() {
                            div { class: "error-message", "Could not load the voices: {error}" }
                            button {
                                class: "voice-button",
                                onclick: move |_| catalogue.retry(),
                                "Try again"
                            }
                        }

                        if let Some(idx) = state().editing_speaker_idx {
                            if let Some(speaker) = speakers().get(idx) {
                                SpeakerEditModal {
                                    speaker: speaker.clone(),
                                    taken: voices_of_others(&speakers(), idx),
                                    onclose: move |_| state.write().editing_speaker_idx = None,
                                    onsave: move |updated: SpeakerConfig| {
                                        let mut list = speakers();
                                        if idx < list.len() {
                                            list[idx] = updated;
                                        }
                                        set_speakers(state, list);
                                    }
                                }
                            }
                        }
                    }

                    div { class: "info-box",
                        p { class: "info-title", "How voices are used" }
                        p {
                            "Every speaker is read by a voice of its own from Google's voice library, in the \
                             speaker's accent: British, American, Australian, Irish, Indian English and more. \
                             Voices are picked automatically; under Customize speakers, Listen plays a voice \
                             before anything is recorded and Another voice swaps it. The script is read in short \
                             chunks and joined; chunks already read for the same words and voices are reused at \
                             no cost."
                        }
                    }
                }

                // Column 3: results
                div { class: "generator-panel",
                    h2 { class: "panel-header", "Results" }

                    if let Some(error) = state().script_error.clone() {
                        div { class: "error-box", span { class: "error-icon", "!" } span { "{error}" } }
                    }

                    if let Some(note) = state().pipeline_note.clone() {
                        div { class: "note-box", span { class: "note-icon", "!" } span { "{note}" } }
                    }

                    if let Some(passage) = state().passage.clone() {
                        div { class: "script-result",
                            div { class: "success-banner",
                                span { class: "success-icon", "\u{2713}" }
                                span { "Script ready: {passage.word_count()} words, about {passage.estimated_minutes():.1} min" }
                            }

                            IssueList { issues: state().passage_issues.clone() }

                            if passage.speakers_changed(&speakers()).script {
                                div { class: "note-box",
                                    span { class: "note-icon", "!" }
                                    div { class: "note-body",
                                        span { "The speakers changed after this script was written; names, pronouns and wording may no longer fit." }
                                        div { class: "note-actions",
                                            button {
                                                class: "voice-button",
                                                disabled: state().locked(),
                                                onclick: handle_rewrite,
                                                if state().tasks.is_empty() { "Rewrite the script" } else { "Rewrite script and questions" }
                                            }
                                            button {
                                                class: "voice-button",
                                                disabled: state().locked(),
                                                onclick: handle_keep_script,
                                                "Keep this script"
                                            }
                                        }
                                    }
                                }
                            }

                            div { class: "script-preview",
                                div { class: "preview-header",
                                    h3 { "Script" }
                                    if state().script_edit.is_none() {
                                        button {
                                            class: "edit-task-button",
                                            disabled: state().is_busy(),
                                            onclick: move |_| {
                                                let mut s = state.write();
                                                if let Some(passage) = s.passage.clone() {
                                                    s.script_edit = Some(ScriptEdit::open(&passage));
                                                }
                                            },
                                            "Edit script"
                                        }
                                    }
                                }
                                if let Some(edit) = state().script_edit.clone() {
                                    ScriptEditor {
                                        text: edit.text,
                                        error: edit.error,
                                        disabled: state().is_busy(),
                                        oninput: move |text: String| {
                                            if let Some(edit) = state.write().script_edit.as_mut() {
                                                edit.text = text;
                                                edit.error = None;
                                            }
                                        },
                                        onapply: move |_| apply_script_edit(state, speakers()),
                                        oncancel: move |_| state.write().script_edit = None,
                                    }
                                } else {
                                    pre { class: "script-content", "{passage.script_text()}" }
                                }
                            }

                            div { class: "download-buttons",
                                button {
                                    class: "download-button primary",
                                    disabled: state().is_generating_tasks || state().script_edit.is_some(),
                                    onclick: handle_generate_tasks,
                                    if state().is_generating_tasks { "Writing questions..." } else { "Generate questions" }
                                }
                                button {
                                    class: "download-button secondary",
                                    disabled: state().is_generating_audio || !catalogue.is_ready() || state().script_edit.is_some(),
                                    title: if catalogue.is_ready() { "" } else { "Waiting for the list of voices" },
                                    onclick: handle_generate_audio,
                                    if state().is_generating_audio { "Recording..." } else { "Generate audio" }
                                }
                                if state().audio.is_some() {
                                    button {
                                        class: "download-button secondary",
                                        disabled: state().is_generating_audio || !catalogue.is_ready() || state().script_edit.is_some(),
                                        title: "Reads every chunk again instead of reusing the earlier take, and pays for this part's speech again.",
                                        onclick: handle_new_take,
                                        "New take (skip cache)"
                                    }
                                }
                                button {
                                    class: "download-button secondary",
                                    title: "The words of the script, without speech tags such as <sigh>",
                                    onclick: move |_| {
                                        let script = state.peek().passage.as_ref().map(|p| Content::Text(p.transcript_text()));
                                        download_part(state, script, Some("script"), "txt");
                                    },
                                    "Download script"
                                }
                                button {
                                    class: "download-button info",
                                    onclick: move |_| {
                                        let transcript = part_transcript(&state.peek()).map(Content::Text);
                                        download_part(state, transcript, Some("transcript"), "md");
                                    },
                                    "Download transcript (Markdown)"
                                }
                            }

                            if let Some(error) = state().tasks_error.clone() {
                                div { class: "error-box", span { class: "error-icon", "!" } span { "{error}" } }
                            }

                            if !state().tasks.is_empty() {
                                if let Some(spec) = part_spec.clone() {
                                    {
                                        let tasks = state().tasks.clone();
                                        let paper = markdown::render_part_paper(&spec, &tasks);
                                        let key = markdown::render_key(&tasks);
                                        rsx! {
                                            IssueList { issues: state().task_issues.clone() }
                                            div { class: "script-preview",
                                                div { class: "preview-header",
                                                    h3 { "Questions" }
                                                    div { class: "editor-actions",
                                                        for (index, task) in tasks.iter().enumerate() {
                                                            button {
                                                                key: "edit-{index}",
                                                                class: "edit-task-button",
                                                                disabled: !state().may_edit_tasks(),
                                                                onclick: move |_| state.write().editing_task = Some(index),
                                                                "Edit Q{task.spec.range_label()}"
                                                            }
                                                        }
                                                    }
                                                }
                                                pre { class: "script-content", "{paper}" }
                                                h3 { "Key" }
                                                pre { class: "script-content", "{key}" }
                                            }
                                            div { class: "download-buttons",
                                                button {
                                                    class: "download-button primary",
                                                    onclick: move |_| download_part_docx(state),
                                                    "Download paper + key + transcript (DOCX)"
                                                }
                                                button {
                                                    class: "download-button info",
                                                    onclick: move |_| {
                                                        let paper = part_paper_markdown(&state.peek()).map(Content::Text);
                                                        download_part(state, paper, None, "md");
                                                    },
                                                    "Download paper + key + transcript (Markdown)"
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            if let Some(error) = state().audio_error.clone() {
                                div { class: "error-box", span { class: "error-icon", "!" } span { "{error}" } }
                            }

                            if state().audio_job_id.is_some() && !state().is_generating_audio && state().audio.is_none() {
                                div { class: "download-buttons",
                                    button {
                                        class: "download-button info",
                                        onclick: handle_check_audio,
                                        "Check again"
                                    }
                                }
                            }

                            if state().recording_stale() {
                                div { class: "note-box",
                                    span { class: "note-icon", "!" }
                                    span { "A voice changed after this recording was made; generate the audio again." }
                                }
                            }
                            if state().recording_script_stale() {
                                div { class: "note-box",
                                    span { class: "note-icon", "!" }
                                    span { "The script changed after this recording was made; generate the audio again." }
                                }
                            }

                            if let Some(track) = state().audio.clone() {
                                AudioPlayerSection {
                                    src: audio_url(&track.location),
                                    duration_ms: Some(track.duration_ms),
                                    ondownload: move |_| download_part_wav(state),
                                }
                            }
                        }
                    } else if !state().is_generating_script && state().script_error.is_none() {
                        div { class: "empty-state",
                            p { "Choose a part, describe the topic and generate. Questions and audio follow from the script, together or step by step." }
                        }
                    }
                }
            }

            div { class: "generate-button-container",
                button {
                    class: "generate-button",
                    disabled: state().locked(),
                    title: if state().script_edit.is_some() { "Apply or cancel the script edit first" } else { "" },
                    onclick: handle_generate_all,
                    if state().is_busy() { "Working..." } else { "Generate script, questions and audio" }
                }
                button {
                    class: "generate-button secondary",
                    disabled: state().locked(),
                    title: if state().script_edit.is_some() { "Apply or cancel the script edit first" } else { "" },
                    onclick: handle_generate_script,
                    "Script only"
                }
            }

            DebugInfoBox {
                text: format_part_debug_info(&state(), None),
            }

            if let Some((message, submessage)) = state().busy_message() {
                LoadingPopup {
                    message,
                    submessage,
                    oncancel: move |_| state.write().cancel(),
                }
            }

            if let Some(index) = state().editing_task {
                if let Some(task) = state().tasks.get(index).cloned() {
                    TaskEditModal {
                        key: "{state().run}-{index}",
                        task,
                        onclose: move |_| state.write().editing_task = None,
                        onsave: move |edited: Task| apply_task_edit(state, index, edited),
                    }
                }
            }
        }
    }
}

/// Validates the form before a script request leaves the browser.
fn build_script_request(
    state: &HomeState,
    speakers: Vec<SpeakerConfig>,
) -> Result<PassageRequest, String> {
    let request = PassageRequest {
        format: state.format,
        part: state.part,
        topic: state.topic.clone(),
        speakers,
        expressive: state.expressive,
    };
    request.validate().map_err(|e| e.to_string())?;
    Ok(request)
}

/// What this part's downloads are named after: the format and part, and the
/// script's topic. `None` before there is a script.
fn part_name(state: &HomeState) -> Option<NameRequest> {
    let passage = state.passage.as_ref()?;
    Some(NameRequest {
        test_type: test_type(&state.format.format(), Some(state.part)),
        source: vec![passage.topic.clone()],
        exam: None,
        provider: state.text_provider,
    })
}

/// Downloads one file of the part's draft: its content as it is now, its
/// name once the summary is here (`ui::naming`).
fn download_part(
    state: Signal<HomeState>,
    content: Option<Content>,
    role: Option<&'static str>,
    extension: &'static str,
) {
    let (Some(request), Some(content)) = (part_name(&state.peek()), content) else {
        return;
    };
    spawn_forever(download(state, request, content, role, extension));
}

/// Paper, key and transcript as DOCX, once there are questions.
fn download_part_docx(state: Signal<HomeState>) {
    let document = {
        let s = state.peek();
        let format = s.format.format();
        format
            .part(s.part)
            .filter(|_| !s.tasks.is_empty())
            .map(|spec| {
                let speakers = effective_speakers(&s);
                let transcript = s.passage.as_ref().map(|p| (p, speakers.as_slice()));
                Content::Bytes(
                    docx::render_part_docx(spec, &s.tasks, transcript),
                    docx::DOCX_MIME,
                )
            })
    };
    download_part(state, document, None, "docx");
}

/// The finished recording, straight from the server.
fn download_part_wav(state: Signal<HomeState>) {
    let link = state
        .peek()
        .audio
        .as_ref()
        .map(|track| Content::Link(audio_url(&track.location)));
    download_part(state, link, None, "wav");
}

/// The script as a Markdown transcript, voices described.
fn part_transcript(state: &HomeState) -> Option<String> {
    let passage = state.passage.as_ref()?;
    Some(markdown::render_transcript(
        passage,
        &effective_speakers(state),
    ))
}

/// Paper, key and transcript as one Markdown file.
fn part_paper_markdown(state: &HomeState) -> Option<String> {
    let format = state.format.format();
    let spec = format.part(state.part)?;
    let paper = markdown::render_part_paper(spec, &state.tasks);
    let key = markdown::render_key(&state.tasks);
    let transcript = part_transcript(state).unwrap_or_default();
    Some(format!("{paper}\n### Key\n\n{key}\n{transcript}"))
}

/// True while `run` is still the run whose results the state expects.
fn still_current(state: Signal<HomeState>, run: u32) -> bool {
    state.peek().run == run
}

/// Generates the script and stores the draft. Returns the passage so a
/// pipeline can carry on with it.
async fn run_script(
    mut state: Signal<HomeState>,
    run: u32,
    request: PassageRequest,
) -> Option<Passage> {
    let provider = state.peek().text_provider;
    state.write().is_generating_script = true;
    let outcome = generate_passage(request, None, provider).await;
    if !still_current(state, run) {
        return None;
    }
    let passage = {
        let mut s = state.write();
        s.is_generating_script = false;
        match outcome {
            Ok(draft) => {
                s.passage = Some(draft.passage.clone());
                s.passage_issues = draft.issues;
                s.script_error = None;
                s.tasks.clear();
                s.task_issues.clear();
                s.tasks_error = None;
                s.editing_task = None;
                s.audio = None;
                s.audio_job_id = None;
                s.audio_error = None;
                s.recorded_for.clear();
                s.recorded_lines.clear();
                s.naming.new_draft();
                Some(draft.passage)
            }
            Err(e) => {
                s.script_error = Some(format!("Script generation failed: {e}"));
                None
            }
        }
    };
    // The summary for the download names, ready before the first file is.
    // (Bound first: an `if let` would hold the read across `prefetch`'s write.)
    if passage.is_some() {
        let request = part_name(&state.peek());
        if let Some(request) = request {
            prefetch(state, request.source, request.exam, request.provider);
        }
    }
    passage
}

/// Generates every task block of the part, one after another, appending each
/// draft as it arrives.
async fn run_tasks(
    mut state: Signal<HomeState>,
    run: u32,
    format: FormatId,
    part: u8,
    passage: Passage,
    speakers: Vec<SpeakerConfig>,
) {
    let task_count = format
        .format()
        .part(part)
        .map(|p| p.tasks.len())
        .unwrap_or(0);
    let provider = state.peek().text_provider;
    let had_tasks = {
        let mut s = state.write();
        s.tasks_error = None;
        s.editing_task = None;
        s.is_generating_tasks = true;
        !s.tasks.is_empty()
    };
    let mut new_tasks = Vec::with_capacity(task_count);
    let mut new_issues = Vec::new();
    let mut error = None;
    for task_index in 0..task_count {
        let request = TaskRequest {
            format,
            part,
            task_index,
            passage: passage.clone(),
            speakers: speakers.clone(),
        };
        let outcome = generate_task(request, None, provider).await;
        if !still_current(state, run) {
            return;
        }
        match outcome {
            Ok(draft) => {
                new_tasks.push(draft.task);
                new_issues.extend(draft.issues);
            }
            Err(e) => {
                error = Some(format!("Question generation failed: {e}"));
                break;
            }
        }
    }
    let complete = {
        let mut s = state.write();
        s.is_generating_tasks = false;
        match error {
            None if new_tasks.len() == task_count => {
                if had_tasks {
                    s.naming.new_draft();
                }
                s.tasks = new_tasks;
                s.task_issues = new_issues;
                true
            }
            Some(err) => {
                s.tasks_error = Some(err);
                if !had_tasks && !new_tasks.is_empty() {
                    s.tasks = new_tasks;
                    s.task_issues = new_issues;
                }
                false
            }
            None => false,
        }
    };
    if complete && prefs::auto_download() {
        download_part_docx(state);
    }
}

/// Starts the recording job and waits for its WAV.
async fn run_audio(mut state: Signal<HomeState>, run: u32, request: AudioRequest) {
    let lines = request.passage.lines.clone();
    let is_fresh = request.fresh;
    {
        let mut s = state.write();
        s.is_generating_audio = true;
        s.audio_error = None;
    }
    let started = start_part_audio(request, None).await;
    if !still_current(state, run) {
        return;
    }
    let started = match started {
        Ok(started) => started,
        Err(e) => {
            let mut s = state.write();
            s.audio_error = Some(format!("Could not start the recording: {e}"));
            s.is_generating_audio = false;
            return;
        }
    };
    {
        // Keep the voices the server records with (the same rule as here,
        // so normally nothing changes), and note them as the recording's.
        let mut s = state.write();
        // A new take gets a new download name; the first recording keeps the
        // one the questions may already have.
        if s.audio.is_some() || is_fresh {
            s.naming.new_draft();
        }
        if effective_speakers(&s) != started.speakers {
            s.custom_speakers = started.speakers.clone();
        }
        s.audio = None;
        s.recorded_for = started.speakers;
        s.recorded_lines = lines;
        s.audio_job_id = Some(started.job_id.clone());
    }
    fetch_audio(state, run, started.job_id).await;
}

/// Waits for a started job and records where its WAV is; also behind "Check again".
async fn fetch_audio(mut state: Signal<HomeState>, run: u32, job_id: String) {
    state.write().is_generating_audio = true;
    let outcome = wait_for_job(&job_id, PART_AUDIO_POLL_MS, PART_AUDIO_DEADLINE_MS, |_| {}).await;
    if !still_current(state, run) {
        return;
    }
    let ready = {
        let mut s = state.write();
        let ready = match outcome {
            Ok(job) => match job.track {
                Some(track) => {
                    s.audio = Some(track);
                    s.audio_job_id = None;
                    true
                }
                None => {
                    s.audio_error = Some("The recording finished but its file is missing".into());
                    false
                }
            },
            Err(message) => {
                s.audio_error = Some(message);
                false
            }
        };
        s.is_generating_audio = false;
        ready
    };
    if ready && prefs::auto_download() {
        download_part_wav(state);
    }
}

/// Formats safe diagnostic metadata for the One part page (never API keys or prompts).
pub(crate) fn format_part_debug_info(state: &HomeState, stamp: Option<&str>) -> String {
    let mut lines = vec![
        format!("version: v{}", env!("CARGO_PKG_VERSION")),
        "page: One part".to_string(),
        format!("format: {}", state.format.key()),
        format!("part: {}", state.part),
        format!(
            "text_provider: {}",
            state.text_provider.map_or("default", TextProvider::key)
        ),
        format!(
            "recording_job: {}",
            state.audio_job_id.as_deref().unwrap_or("none")
        ),
        format!(
            "stale: script={}, voices={}",
            state.recording_script_stale(),
            state.recording_stale()
        ),
    ];
    if let Some(stamp) = stamp {
        lines.push(format!("time: {stamp}"));
    }
    let mut errors = Vec::new();
    if let Some(err) = &state.topic_error {
        errors.push(format!("topic: {err}"));
    }
    if let Some(err) = &state.script_error {
        errors.push(format!("script: {err}"));
    }
    if let Some(err) = &state.tasks_error {
        errors.push(format!("tasks: {err}"));
    }
    if let Some(err) = &state.audio_error {
        errors.push(format!("audio: {err}"));
    }
    if let Some(note) = &state.pipeline_note {
        errors.push(format!("note: {note}"));
    }
    if errors.is_empty() {
        lines.push("errors: none".to_string());
    } else {
        lines.push("errors:".to_string());
        for err in errors {
            lines.push(format!("  - {err}"));
        }
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_debug_info_lists_metadata_and_errors_without_secrets() {
        let mut state = HomeState::default();
        state.format = FormatId::IeltsListening;
        state.part = 3;
        state.text_provider = Some(TextProvider::Anthropic);
        state.audio_job_id = Some("job-part-99".into());
        state.script_error = Some("503 busy".into());

        let text = format_part_debug_info(&state, Some("07-12-2026_18-30-00"));
        assert!(text.contains(&format!("version: v{}", env!("CARGO_PKG_VERSION"))));
        assert!(text.contains("page: One part"));
        assert!(text.contains("format: ielts"));
        assert!(text.contains("part: 3"));
        assert!(text.contains("text_provider: anthropic"));
        assert!(text.contains("recording_job: job-part-99"));
        assert!(text.contains("time: 07-12-2026_18-30-00"));
        assert!(text.contains("script: 503 busy"));
        assert!(!text.contains("GEMINI_API_KEY"));
        assert!(!text.contains("ANTHROPIC_API_KEY"));
    }
}
