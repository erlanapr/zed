use crate::git_graph::GitGraph;
use git::repository::RepoPath;
use gpui::{
    Action, App, Context, Entity, EventEmitter, FocusHandle, Focusable, Pixels, Render, WeakEntity,
    Window, actions, px,
};
use project::git_store::{GitStore, RepositoryId};
use ui::prelude::*;
use workspace::{
    Workspace,
    dock::{DockPosition, Panel, PanelEvent},
};

actions!(
    file_history_panel,
    [
        /// Toggles focus on the file history panel.
        ToggleFocus
    ]
);

const FILE_HISTORY_PANEL_KEY: &str = "FileHistoryPanel";

pub fn init(cx: &mut App) {
    cx.observe_new(|workspace: &mut Workspace, _, _| {
        workspace.register_action(|workspace, _: &ToggleFocus, window, cx| {
            workspace.toggle_panel_focus::<FileHistoryPanel>(window, cx);
        });
    })
    .detach();
}

struct FileHistory {
    repo_id: RepositoryId,
    repo_path: RepoPath,
    graph: Entity<GitGraph>,
}

pub struct FileHistoryPanel {
    focus_handle: FocusHandle,
    workspace: WeakEntity<Workspace>,
    history: Option<FileHistory>,
    position: DockPosition,
}

impl FileHistoryPanel {
    fn new(workspace: WeakEntity<Workspace>, cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            workspace,
            history: None,
            position: DockPosition::Left,
        }
    }

    pub(crate) fn show_history(
        workspace: &mut Workspace,
        repo_id: RepositoryId,
        git_store: Entity<GitStore>,
        repo_path: RepoPath,
        window: &mut Window,
        cx: &mut Context<Workspace>,
    ) {
        let panel = match workspace.panel::<Self>(cx) {
            Some(panel) => panel,
            None => {
                let workspace_handle = workspace.weak_handle();
                let panel = cx.new(|cx| Self::new(workspace_handle, cx));
                workspace.add_panel(panel.clone(), window, cx);
                panel
            }
        };

        panel.update(cx, |panel, cx| {
            let is_showing_requested_file = panel.history.as_ref().is_some_and(|history| {
                history.repo_id == repo_id && history.repo_path == repo_path
            });
            if !is_showing_requested_file {
                let workspace = panel.workspace.clone();
                let graph_repo_path = repo_path.clone();
                let graph = cx.new(|cx| {
                    GitGraph::new_file_history_sidebar(
                        repo_id,
                        git_store,
                        workspace,
                        graph_repo_path,
                        window,
                        cx,
                    )
                });
                panel.history = Some(FileHistory {
                    repo_id,
                    repo_path,
                    graph,
                });
                cx.notify();
            }
        });

        workspace.focus_panel::<Self>(window, cx);
    }
}

impl EventEmitter<PanelEvent> for FileHistoryPanel {}

impl Focusable for FileHistoryPanel {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        match &self.history {
            Some(history) => history.graph.focus_handle(cx),
            None => self.focus_handle.clone(),
        }
    }
}

impl Render for FileHistoryPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.theme().colors();
        let file_label = self.history.as_ref().map(|history| {
            let file_name = history
                .repo_path
                .file_name()
                .unwrap_or_else(|| history.repo_path.as_unix_str())
                .to_string();
            Label::new(file_name).truncate()
        });

        v_flex()
            .id("file-history-panel")
            .key_context("FileHistoryPanel")
            .track_focus(&self.focus_handle)
            .size_full()
            .bg(colors.panel_background)
            .child(
                h_flex()
                    .h(px(32.))
                    .flex_none()
                    .px_2()
                    .gap_2()
                    .border_b_1()
                    .border_color(colors.border)
                    .child(
                        Label::new("FILE HISTORY")
                            .size(LabelSize::Small)
                            .color(Color::Muted),
                    )
                    .children(file_label),
            )
            .child(match &self.history {
                Some(history) => div()
                    .flex_1()
                    .min_h_0()
                    .child(history.graph.clone())
                    .into_any_element(),
                None => h_flex()
                    .flex_1()
                    .justify_center()
                    .child(
                        Label::new("Right-click a file and choose View File History")
                            .color(Color::Muted),
                    )
                    .into_any_element(),
            })
    }
}

impl Panel for FileHistoryPanel {
    fn persistent_name() -> &'static str {
        "FileHistoryPanel"
    }

    fn panel_key() -> &'static str {
        FILE_HISTORY_PANEL_KEY
    }

    fn position(&self, _window: &Window, _cx: &App) -> DockPosition {
        self.position
    }

    fn position_is_valid(&self, position: DockPosition) -> bool {
        matches!(position, DockPosition::Left | DockPosition::Right)
    }

    fn set_position(
        &mut self,
        position: DockPosition,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.position = position;
        cx.notify();
    }

    fn default_size(&self, _window: &Window, _cx: &App) -> Pixels {
        px(380.)
    }

    fn icon(&self, _window: &Window, _cx: &App) -> Option<IconName> {
        Some(IconName::HistoryRerun)
    }

    fn icon_tooltip(&self, _window: &Window, _cx: &App) -> Option<&'static str> {
        Some("File History")
    }

    fn toggle_action(&self) -> Box<dyn Action> {
        Box::new(ToggleFocus)
    }

    fn activation_priority(&self) -> u32 {
        8
    }
}
