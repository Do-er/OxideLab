use super::*;

pub(in crate::workspace) use oxideterm_gpui_ui::separator::{
    SIDEBAR_RESIZE_HOTZONE_WIDTH, sidebar_resize_hotzone_chrome,
};
const EMBEDDED_SFTP_SPLIT_HANDLE_SIZE: f32 = 7.0;
const EMBEDDED_SFTP_SPLIT_LINE_SIZE: f32 = 1.0;
const EMBEDDED_SFTP_SPLIT_HOVER_ALPHA: u32 = 0x1f;
const ACTIVITY_TOOLBAR_BUTTON_SIZE: f32 = 28.0;
const ACTIVITY_TOOLBAR_ICON_SIZE: f32 = 15.0;
const ACTIVITY_TOOLBAR_GROUP_PADDING: f32 = 2.0;
const ACTIVITY_EMPTY_STATE_ICON_SIZE: f32 = 20.0;
const ACTIVITY_TOOLBAR_ACTIVE_BACKGROUND_ALPHA: u32 = 0x1f;
const ACTIVITY_TOOLBAR_ACTIVE_BORDER_ALPHA: u32 = 0x52;

pub(in crate::workspace) fn context_sidebar_frame_chrome(
    total_width: f32,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id("context-right-sidebar-frame")
        .relative()
        .flex_none()
        .w(px(total_width))
        .h_full()
        .min_w_0()
        .flex()
        .flex_row()
}

pub(in crate::workspace) fn context_sidebar_region_chrome() -> gpui::Div {
    div().relative().flex_1().min_w(px(0.0)).h_full().min_h_0()
}

pub(in crate::workspace) fn sidebar_resize_hotzone_origin(seam: f32) -> f32 {
    seam - SIDEBAR_RESIZE_HOTZONE_WIDTH
}

impl WorkspaceApp {
    pub(in crate::workspace) fn render_animated_context_sidebar_frame(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let expanded_width = self.ai_entity.read(cx).chat_ui().sidebar_width;
        self.context_sidebar_motion
            .retarget(if self.context_sidebar_visible() {
                expanded_width
            } else {
                0.0
            });
        let content = div()
            .flex_none()
            .w(px(expanded_width))
            .h_full()
            // Past the minimum the width stops changing, so the dimmed body is
            // what tells the user the extra travel is heading somewhere.
            .when(self.context_sidebar_dragged_past_minimum, |content| {
                content.opacity(CONTEXT_SIDEBAR_COLLAPSE_PENDING_OPACITY)
            })
            .child(self.render_context_right_sidebar_frame(window, cx));
        self.context_sidebar_motion.animate(
            &self.tokens,
            "workspace-right-sidebar-motion",
            div().h_full().flex_none().overflow_hidden().child(content),
            |viewport, width| viewport.w(px(width)),
        )
    }

    pub(in crate::workspace) fn render_context_right_sidebar_frame(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        context_sidebar_frame_chrome(self.ai_entity.read(cx).chat_ui().sidebar_width)
            .child(self.render_context_right_sidebar_region(window, cx))
            .child(oxideterm_gpui_ui::surface::panel_edge_highlight(
                &self.tokens,
                self.workspace_sidebar_background(self.tokens.ui.bg).a,
                0.0,
            ))
            .into_any_element()
    }

    /// Resolves the plugin panel currently selected in the context drawer.
    /// The selection itself stays owned by the plugin manager state; this only
    /// joins it with the registry contribution needed for title and schema.
    pub(in crate::workspace) fn active_plugin_sidebar_panel(
        &self,
        cx: &App,
    ) -> Option<plugin_host::NativePluginRuntimeSidebarPanelContribution> {
        let selection = self.plugin_manager_state(cx).active_sidebar_panel.clone()?;
        self.plugin_entity
            .read(cx)
            .registry()
            .contributions()
            .runtime_sidebar_panels()
            .into_iter()
            .find(|panel| {
                panel.plugin_id == selection.plugin_id && panel.panel_id == selection.panel_id
            })
    }

    pub(in crate::workspace) fn render_context_right_sidebar_region(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.tokens.ui;
        let (title, panel_key, icon) = match self.active_context_sidebar_panel {
            ContextSidebarPanel::Sessions => (
                self.i18n.t("sidebar.panels.sessions"),
                "sessions".to_string(),
                LucideIcon::Zap,
            ),
            ContextSidebarPanel::Connections => (
                self.i18n.t("sidebar.panels.session_manager"),
                "connections".to_string(),
                LucideIcon::GraphStar,
            ),
            ContextSidebarPanel::Assistant => (
                self.i18n.t("sidebar.panels.ai"),
                "assistant".to_string(),
                LucideIcon::Sparkles,
            ),
            ContextSidebarPanel::HostTools => {
                let tool = self.host_tools.read(cx).active_tool();
                (
                    self.i18n.t(tool.label_key()),
                    "host-tools".to_string(),
                    tool.icon(),
                )
            }
            ContextSidebarPanel::PluginPanel => match self.active_plugin_sidebar_panel(cx) {
                Some(panel) => (
                    panel.title.clone(),
                    format!("plugin:{}/{}", panel.plugin_id, panel.panel_id),
                    LucideIcon::from_plugin_name(&panel.icon),
                ),
                None => (
                    self.i18n.t("sidebar.panels.plugins"),
                    "plugin-placeholder".to_string(),
                    LucideIcon::Puzzle,
                ),
            },
        };
        context_sidebar_region_chrome()
            .id("context-sidebar-region")
            .child(
                div()
                    .size_full()
                    .min_w_0()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .flex_none()
                            // The right sidebar header sits beside the main
                            // tabbar, so keep both chrome rows exactly aligned.
                            .h(px(self.tokens.metrics.tabbar_height))
                            .flex()
                            .flex_row()
                            .items_center()
                            .px_3()
                            // Match the center tab bar's chrome opacity instead
                            // of inheriting the more transparent sidebar body.
                            .bg(self.workspace_chrome_background(theme.bg))
                            .border_b_1()
                            .border_color(self.workspace_chrome_divider())
                            .child(
                                self.render_context_sidebar_panel_title(
                                    &panel_key, title, icon, cx,
                                ),
                            )
                            .when(
                                self.active_context_sidebar_panel == ContextSidebarPanel::HostTools,
                                |header| header.child(self.render_host_tool_monitoring_toggle(cx)),
                            )
                            .when(
                                self.active_context_sidebar_panel == ContextSidebarPanel::Sessions,
                                |header| {
                                    header
                                        .child(self.render_session_search_button(cx))
                                        .child(self.render_session_sort_button(cx))
                                        .child(self.render_sidebar_action(
                                            LucideIcon::Trash2,
                                            SidebarActionKind::ClearInactiveSessions,
                                            cx,
                                        ))
                                },
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .flex_1()
                            .min_h_0()
                            .flex()
                            .flex_col()
                            .overflow_hidden()
                            // Keep the sidebar tint below the titlebar so the
                            // translucent chrome is composited exactly once.
                            .bg(self.workspace_sidebar_background(theme.bg))
                            .child({
                                let content = match self.active_context_sidebar_panel {
                                    ContextSidebarPanel::Sessions => {
                                        self.render_sessions_context_panel(window, cx)
                                    }
                                    ContextSidebarPanel::Connections => {
                                        self.render_session_manager_surface(window, cx)
                                    }
                                    ContextSidebarPanel::Assistant => {
                                        self.render_ai_sidebar_content(cx)
                                    }
                                    ContextSidebarPanel::HostTools => {
                                        self.render_host_tools_context_panel(cx)
                                    }
                                    ContextSidebarPanel::PluginPanel => {
                                        self.render_native_plugin_sidebar_content(cx)
                                    }
                                };
                                // Content refreshes and virtual-list remounts are not panel
                                // entrances. The frame owns explicit open/close motion.
                                div().size_full().flex().flex_col().child(content)
                            }),
                    ),
            )
            .on_hover(cx.listener(
                |this, hovered: &bool, _window, cx| {
                    this.set_context_sidebar_drawer_hovered(*hovered, cx);
                },
            ))
            .into_any_element()
    }

    pub(in crate::workspace) fn render_context_right_sidebar_resize_hotzone(
        &mut self,
        top_offset: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.tokens.ui;
        let activity_width = self.tokens.metrics.activity_bar_width;
        let hotzone = sidebar_resize_hotzone_chrome(
            "context-right-sidebar-resize-hotzone",
            if self.ai_entity.read(cx).chat_ui().sidebar_resizing {
                rgb(theme.accent)
            } else {
                self.workspace_chrome_divider()
            },
            false,
        )
        .top(px(top_offset))
        .bottom_0()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, event: &gpui::MouseDownEvent, window, cx| {
                this.start_ai_sidebar_resize(event, window, cx);
                window.prevent_default();
                cx.stop_propagation();
            }),
        )
        .on_hover(cx.listener(|this, hovered, _window, cx| {
            if this.sidebar_resize_hotzone_hovered != *hovered {
                this.sidebar_resize_hotzone_hovered = *hovered;
                cx.notify();
            }
        }));
        self.context_sidebar_motion.animate(
            &self.tokens,
            "right-sidebar-edge-motion",
            hotzone,
            move |edge, width| {
                edge.right(px(sidebar_resize_hotzone_origin(activity_width + width)))
            },
        )
    }

    pub(in crate::workspace) fn render_context_sidebar_panel_title(
        &self,
        panel_key: &str,
        title: String,
        icon: LucideIcon,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.tokens.ui;
        self.render_window_drag_content_region(
            "context-sidebar-titlebar-title",
            div()
                .w_full()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(Self::render_lucide_icon(icon, 16.0, rgb(theme.accent)))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .truncate()
                        .text_size(px(13.0))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(rgb(theme.text))
                        .child(self.render_display_text_with_role(
                            SelectableTextRole::NonSelectable,
                            "context-sidebar-title",
                            panel_key,
                            title,
                            theme.text,
                            cx,
                        )),
                )
                .into_any_element(),
            cx,
        )
    }

    fn render_sessions_context_panel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .when(
                self.disclosure_motions
                    .retained("session-search", self.session_search_open),
                |panel| {
                    panel.child(self.disclosure_motions.render(
                        "session-search",
                        &self.tokens,
                        div()
                            .flex_none()
                            .overflow_hidden()
                            .child(self.render_session_search_input(cx)),
                        Some(36.0),
                    ))
                },
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .child(self.render_sessions_context_content(window, cx)),
            )
            .child(self.render_active_sessions_footer(cx))
            .into_any_element()
    }

    fn render_sessions_context_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let sessions = self.render_active_sessions_sidebar_content(cx);
        if self.embedded_sftp_node_id.is_none() {
            return div()
                .size_full()
                .flex()
                .flex_col()
                .min_h(px(0.0))
                .child(sessions)
                .into_any_element();
        }
        let sftp = self.render_sftp_sidebar_surface(window, cx);
        let session_fraction = self
            .settings_store
            .settings()
            .sftp
            .sidebar_session_fraction
            .clamp(
                EMBEDDED_SFTP_MIN_SESSION_FRACTION,
                EMBEDDED_SFTP_MAX_SESSION_FRACTION,
            );
        let file_fraction = 1.0 - session_fraction;
        let split_line_top =
            (EMBEDDED_SFTP_SPLIT_HANDLE_SIZE - EMBEDDED_SFTP_SPLIT_LINE_SIZE) / 2.0;
        let split_line_color = if self.embedded_sftp_sidebar_resizing {
            rgb(self.tokens.ui.accent)
        } else {
            rgb(self.tokens.ui.border)
        };
        let split_hover_bg =
            rgba((self.tokens.ui.accent << 8) | EMBEDDED_SFTP_SPLIT_HOVER_ALPHA);
        let workspace = cx.entity();
        // Embedded SFTP is a subordinate surface of Active Sessions. The upper
        // navigator and lower file browser scroll independently, while the
        // measured split owns pointer coordinates across optional drawer rows.
        div()
            .debug_selector(|| "embedded-sftp-sidebar-split".to_string())
            .flex_1()
            .min_h(px(0.0))
            .w_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(
                div()
                    .flex_grow_0()
                    .flex_shrink_1()
                    .flex_basis(relative(session_fraction))
                    .min_h(px(0.0))
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .child(sessions),
            )
            .child(
                div()
                    .id("embedded-sftp-sidebar-splitter")
                    .flex_none()
                    .relative()
                    .h(px(EMBEDDED_SFTP_SPLIT_HANDLE_SIZE))
                    .w_full()
                    .cursor(CursorStyle::ResizeRow)
                    .hover(move |handle| handle.bg(split_hover_bg))
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .top(px(split_line_top))
                            .h(px(EMBEDDED_SFTP_SPLIT_LINE_SIZE))
                            .bg(split_line_color),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, event: &MouseDownEvent, window, cx| {
                            this.start_embedded_sftp_sidebar_resize(event, cx);
                            window.prevent_default();
                            cx.stop_propagation();
                        }),
                    ),
            )
            .child(
                div()
                    .flex_grow_0()
                    .flex_shrink_1()
                    .flex_basis(relative(file_fraction))
                    .min_h(px(0.0))
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .child(sftp),
            )
            .on_children_prepainted(move |bounds, _, cx| {
                let (Some(first), Some(last)) = (bounds.first(), bounds.last()) else {
                    return;
                };
                workspace.update(cx, |this, cx| {
                    this.record_embedded_sftp_sidebar_split_bounds(
                        Bounds::from_corners(first.origin, last.bottom_right()),
                        cx,
                    );
                });
            })
            .into_any_element()
    }

    pub(in crate::workspace) fn render_sidebar_action(
        &self,
        icon: LucideIcon,
        action: SidebarActionKind,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.tokens.ui;
        let (label, disabled) = match action {
            SidebarActionKind::ClearInactiveSessions => (
                self.i18n.t("sidebar.tooltips.clear_inactive_sessions"),
                !self.has_inactive_sessions(cx),
            ),
        };
        let icon_color = if disabled {
            rgb(theme.text_muted)
        } else {
            rgb(theme.text)
        };

        // Tauri sidebar header actions are icon buttons with title tooltips.
        div()
            .ml_1()
            .child(self.workspace_tooltip_icon_button(
                icon,
                self.tokens.metrics.sidebar_action_icon_size,
                icon_color,
                IconButtonOptions {
                    disabled,
                    ..IconButtonOptions::opaque_toolbar(
                        self.tokens.metrics.sidebar_action_size,
                        ButtonRadius::Md,
                    )
                },
                label,
                "sidebar-action",
                false,
                cx.listener(move |this, _event, window, cx| {
                    match action {
                        SidebarActionKind::ClearInactiveSessions => {
                            this.clear_inactive_sessions(window, cx)
                        }
                    }
                    cx.stop_propagation();
                }),
                cx.entity(),
            ))
            .into_any_element()
    }

    pub(in crate::workspace) fn render_notifications_center_content(
        &self,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let filtered = self
            .notification_center
            .notifications
            .entries
            .iter()
            .rev()
            .filter(|entry| self.notification_matches_filter(entry))
            .cloned()
            .collect::<Vec<_>>();
        let row_count = filtered.len();
        let signatures = notification_sidebar_row_signatures(&filtered);
        let notification_spec = TauriVirtualListSpec::new(
            px(NOTIFICATION_SIDEBAR_ROW_HEIGHT_ESTIMATE),
            NOTIFICATION_SIDEBAR_VIRTUAL_OVERSCAN,
        );
        {
            let mut cache = self.notification_sidebar_list_cache.borrow_mut();
            super::virtual_list::sync_tauri_variable_list_state_by_signatures(
                &self.notification_sidebar_list_state,
                &mut cache,
                "notifications-sidebar",
                &signatures,
                notification_spec,
            );
        }
        let notification_rows = Arc::new(filtered);
        let notification_list_state = self.notification_sidebar_list_state.clone();
        let workspace = cx.entity();

        div()
            .flex_1()
            .min_h(px(0.0))
            .w_full()
            .flex()
            .flex_col()
            .child(self.render_notifications_toolbar(cx))
            .child(
                div()
                    .id("notifications-sidebar-scroll")
                    .flex_1()
                    .min_h(px(0.0))
                    .overflow_hidden()
                    .when(row_count == 0, |content| {
                        content.child(self.render_activity_empty_state(
                            LucideIcon::Inbox,
                            self.i18n.t("event_log.notification_empty"),
                        ))
                    })
                    .when(row_count > 0, |content| {
                        content.child(tauri_virtual_list(
                            notification_list_state,
                            notification_spec,
                            move |index, _window, app| {
                                let rows = notification_rows.clone();
                                let Some(entry) = rows.get(index).cloned() else {
                                    return div().into_any_element();
                                };
                                workspace.update(app, |this, cx| {
                                    this.render_notification_row(&entry, cx)
                                })
                            },
                        ))
                    }),
            )
            .into_any_element()
    }

    fn render_notifications_toolbar(&self, cx: &mut Context<Self>) -> AnyElement {
        let notifications = &self.notification_center.notifications;
        let dnd_enabled = notifications.dnd_enabled;
        let dnd_tooltip = if dnd_enabled {
            self.i18n.t("event_log.dnd.disable")
        } else {
            self.i18n.t("event_log.dnd.enable")
        };
        let status_label = match notifications.filter.status {
            WorkspaceNotificationStatusFilter::All => self.i18n.t("event_log.all"),
            WorkspaceNotificationStatusFilter::Unread => self.i18n.t("event_log.unread"),
        };
        let severity_label = match notifications.filter.severity {
            WorkspaceNotificationSeverityFilter::All => self.i18n.t("event_log.all"),
            WorkspaceNotificationSeverityFilter::Critical => {
                self.i18n.t("event_log.severity.critical")
            }
            WorkspaceNotificationSeverityFilter::Error => self.i18n.t("event_log.severity.error"),
            WorkspaceNotificationSeverityFilter::Warning => self.i18n.t("event_log.severity.warn"),
            WorkspaceNotificationSeverityFilter::Info => self.i18n.t("event_log.severity.info"),
        };
        let kind_label = match notifications.filter.kind {
            WorkspaceNotificationKindFilter::All => self.i18n.t("event_log.all"),
            WorkspaceNotificationKindFilter::Connection => {
                self.i18n.t("event_log.category.connection")
            }
            WorkspaceNotificationKindFilter::Security => {
                self.i18n.t("event_log.category.security")
            }
            WorkspaceNotificationKindFilter::Transfer => self.i18n.t("event_log.category.file"),
            WorkspaceNotificationKindFilter::Update => self.i18n.t("event_log.category.update"),
            WorkspaceNotificationKindFilter::Health => self.i18n.t("event_log.category.health"),
            WorkspaceNotificationKindFilter::Plugin => self.i18n.t("event_log.category.plugin"),
            WorkspaceNotificationKindFilter::Agent => self.i18n.t("event_log.category.agent"),
        };
        let mut active_filters = Vec::new();
        if notifications.filter.status != WorkspaceNotificationStatusFilter::All {
            active_filters.push(status_label.clone());
        }
        if notifications.filter.severity != WorkspaceNotificationSeverityFilter::All {
            active_filters.push(severity_label.clone());
        }
        if notifications.filter.kind != WorkspaceNotificationKindFilter::All {
            active_filters.push(kind_label.clone());
        }
        let active_filter_summary = (!active_filters.is_empty()).then(|| active_filters.join(" · "));

        self.activity_toolbar_shell()
            .flex()
            .items_center()
            .gap(px(4.0))
            .child(
                self.activity_toolbar_group()
                    .child(self.render_activity_icon_button(
                        "notifications-dnd",
                        dnd_tooltip,
                        LucideIcon::Bell,
                        dnd_enabled,
                        |this, _event, _window, cx| {
                            this.notification_center.notifications.dnd_enabled =
                                !this.notification_center.notifications.dnd_enabled;
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(self.render_activity_icon_button(
                        "notifications-filter-status",
                        format!("{}: {status_label}", self.i18n.t("event_log.filter_status")),
                        LucideIcon::ListTree,
                        notifications.filter.status != WorkspaceNotificationStatusFilter::All,
                        |this, _event, _window, cx| {
                            this.cycle_notification_status_filter();
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(self.render_activity_icon_button(
                        "notifications-filter-severity",
                        format!(
                            "{}: {severity_label}",
                            self.i18n.t("event_log.filter_severity")
                        ),
                        LucideIcon::AlertCircle,
                        notifications.filter.severity != WorkspaceNotificationSeverityFilter::All,
                        |this, _event, _window, cx| {
                            this.cycle_notification_severity_filter();
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(self.render_activity_icon_button(
                        "notifications-filter-kind",
                        format!("{}: {kind_label}", self.i18n.t("event_log.filter_category")),
                        LucideIcon::Hash,
                        notifications.filter.kind != WorkspaceNotificationKindFilter::All,
                        |this, _event, _window, cx| {
                            this.cycle_notification_kind_filter();
                            cx.notify();
                        },
                        cx,
                    )),
            )
            .when(dnd_enabled, |toolbar| {
                toolbar.child(oxideterm_gpui_ui::status_pill(
                    &self.tokens,
                    self.i18n.t("event_log.dnd.on"),
                    oxideterm_gpui_ui::StatusPillOptions::new(
                        oxideterm_gpui_ui::StatusTone::Warning,
                    )
                    .compact(),
                ))
            })
            .when_some(active_filter_summary, |toolbar, summary| {
                toolbar.child(oxideterm_gpui_ui::status_pill(
                    &self.tokens,
                    summary,
                    oxideterm_gpui_ui::StatusPillOptions::new(
                        oxideterm_gpui_ui::StatusTone::Accent,
                    )
                    .compact(),
                ))
            })
            .child(div().flex_1())
            .child(
                self.activity_toolbar_group()
                    .child(self.render_activity_icon_button(
                        "notifications-mark-read",
                        self.i18n.t("event_log.mark_all_read"),
                        LucideIcon::Check,
                        false,
                        |this, _event, _window, cx| {
                            this.mark_all_notifications_read();
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(self.render_activity_icon_button(
                        "notifications-clear",
                        self.i18n.t("event_log.clear"),
                        LucideIcon::Trash2,
                        false,
                        |this, _event, _window, cx| {
                            this.clear_notifications();
                            cx.notify();
                        },
                        cx,
                    )),
            )
            .into_any_element()
    }

    fn render_activity_icon_button(
        &self,
        element_id: &'static str,
        tooltip: String,
        icon: LucideIcon,
        active: bool,
        listener: impl Fn(&mut Self, &MouseDownEvent, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.tokens.ui;
        let icon_color = if active {
            rgb(theme.accent)
        } else {
            rgb(theme.text_muted)
        };
        let workspace = cx.entity();
        self.workspace_tooltip_icon_button(
            icon,
            ACTIVITY_TOOLBAR_ICON_SIZE,
            icon_color,
            oxideterm_gpui_ui::button::IconButtonOptions {
                background: active
                    .then(|| rgba((theme.accent << 8) | ACTIVITY_TOOLBAR_ACTIVE_BACKGROUND_ALPHA)),
                border: active
                    .then(|| rgba((theme.accent << 8) | ACTIVITY_TOOLBAR_ACTIVE_BORDER_ALPHA)),
                hover_background: Some(rgb(theme.bg_hover)),
                ..oxideterm_gpui_ui::button::IconButtonOptions::opaque_toolbar(
                    ACTIVITY_TOOLBAR_BUTTON_SIZE,
                    oxideterm_gpui_ui::button::ButtonRadius::Sm,
                )
            },
            tooltip,
            element_id,
            true,
            move |event, window, cx| {
                let _ = workspace.update(cx, |this, cx| listener(this, event, window, cx));
                cx.stop_propagation();
            },
            cx.entity(),
        )
    }

    fn activity_toolbar_shell(&self) -> gpui::Div {
        let theme = self.tokens.ui;
        // The full-page toolbar uses compact grouped controls so icon actions
        // remain subordinate to the notification content and page switcher.
        div()
            .h(px(ACTIVITY_TOOLBAR_BUTTON_SIZE + self.tokens.spacing.three))
            .gap(px(self.tokens.spacing.two))
            .px(px(self.tokens.spacing.three))
            .border_b_1()
            .border_color(rgb(theme.border))
    }

    fn activity_toolbar_group(&self) -> gpui::Div {
        oxideterm_gpui_ui::semantic_surface(
            &self.tokens,
            oxideterm_gpui_ui::SurfaceOptions::new(oxideterm_gpui_ui::SurfaceKind::InsetGroup)
                .padding(oxideterm_gpui_ui::SurfacePadding::None)
                .has_background_image(self.background_surface_active("notification_center")),
        )
        .flex()
        .items_center()
        .gap(px(ACTIVITY_TOOLBAR_GROUP_PADDING))
        .p(px(ACTIVITY_TOOLBAR_GROUP_PADDING))
    }

    fn render_activity_empty_state(&self, icon: LucideIcon, label: String) -> AnyElement {
        let theme = self.tokens.ui;
        oxideterm_gpui_ui::empty_state(
            &self.tokens,
            Self::render_lucide_icon(icon, ACTIVITY_EMPTY_STATE_ICON_SIZE, rgb(theme.accent)),
            label,
            None,
            None,
        )
        .into_any_element()
    }

    pub(in crate::workspace) fn render_notification_row(
        &self,
        entry: &WorkspaceNotificationEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.tokens.ui;
        let id = entry.id;
        let (icon, accent) = match entry.severity {
            WorkspaceNotificationSeverity::Info => (LucideIcon::Info, theme.accent),
            WorkspaceNotificationSeverity::Warning => (LucideIcon::AlertTriangle, theme.warning),
            WorkspaceNotificationSeverity::Error => (LucideIcon::AlertCircle, theme.error),
            WorkspaceNotificationSeverity::Critical => (LucideIcon::Shield, theme.error),
        };
        let kind = notification_kind_label(entry.kind);
        let status_unread = entry.status == WorkspaceNotificationStatus::Unread;
        let timestamp = entry
            .created_at
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|duration| duration.as_secs().to_string())
            .unwrap_or_else(|_| "0".to_string());
        let scope = match &entry.scope {
            WorkspaceNotificationScope::Global => "global".to_string(),
            WorkspaceNotificationScope::Node(node_id) => node_id.clone(),
            WorkspaceNotificationScope::Connection(connection_id) => connection_id.clone(),
        };

        let audit_entry = entry.clone();
        let show_audit = entry.kind == WorkspaceNotificationKind::Security
            || matches!(
                entry.severity,
                WorkspaceNotificationSeverity::Error | WorkspaceNotificationSeverity::Critical
            );

        div()
            .w_full()
            .mb_2()
            .p_2()
            .rounded(px(self.tokens.radii.md))
            .bg(if status_unread {
                rgb(theme.bg_hover)
            } else {
                rgb(theme.bg)
            })
            .border_1()
            .border_color(rgb(theme.border))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(8.0))
                    .child(div().mt(px(1.0)).child(Self::render_lucide_icon(
                        icon,
                        14.0,
                        rgb(accent),
                    )))
                    .child(
                        div()
                            .min_w(px(0.0))
                            .flex_1()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(
                                        div()
                                            .min_w(px(0.0))
                                            .flex_1()
                                            .truncate()
                                            .text_size(px(12.0))
                                            .font_weight(if status_unread {
                                                gpui::FontWeight::SEMIBOLD
                                            } else {
                                                gpui::FontWeight::NORMAL
                                            })
                                            .text_color(rgb(theme.text_heading))
                                            .child(self.render_display_text_with_role(
                                                SelectableTextRole::NonSelectable,
                                                "notification-title",
                                                entry.id,
                                                entry.title.clone(),
                                                theme.text_heading,
                                                cx,
                                            )),
                                    )
                                    .when(
                                        status_unread
                                            && !self.notification_center.notifications.dnd_enabled,
                                        |row| {
                                            row.child(
                                                div()
                                                    .size(px(6.0))
                                                    .rounded_full()
                                                    .bg(rgb(theme.accent)),
                                            )
                                        },
                                    ),
                            )
                            .when_some(entry.body.clone(), |body, detail| {
                                body.child(
                                    div()
                                        .mt_1()
                                        .text_size(px(11.0))
                                        .text_color(rgb(theme.text_muted))
                                        .child(self.render_display_text_with_role(
                                            SelectableTextRole::NonSelectable,
                                            "notification-body",
                                            id,
                                            detail,
                                            theme.text_muted,
                                            cx,
                                        )),
                                )
                            })
                            .child(
                                div()
                                    .mt_1()
                                    .truncate()
                                    .text_size(px(10.0))
                                    .text_color(rgb(theme.text_muted))
                                    .child(self.render_display_text_with_role(
                                        SelectableTextRole::NonSelectable,
                                        "notification-meta",
                                        id,
                                        format!("{timestamp} | {kind} | {scope}"),
                                        theme.text_muted,
                                        cx,
                                    )),
                            ),
                    )
                    .when(show_audit, |row| {
                        row.child(self.workspace_toolbar_action_button(
                            self.i18n.t("event_log.actions.audit_view"),
                            None,
                            oxideterm_gpui_ui::button::ToolbarButtonOptions::default(),
                            cx.listener(move |this, _, window, cx| {
                                this.open_notification_audit(&audit_entry, window, cx);
                                cx.stop_propagation();
                            }),
                        ))
                    })
                    .child(
                        div()
                            .size(px(20.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(self.tokens.radii.sm))
                            .cursor_pointer()
                            .hover(move |button| button.bg(rgb(theme.bg_hover)))
                            .child(Self::render_lucide_icon(
                                LucideIcon::X,
                                12.0,
                                rgb(theme.text_muted),
                            ))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _event, _window, cx| {
                                    this.dismiss_notification(id);
                                    cx.stop_propagation();
                                    cx.notify();
                                }),
                            ),
                    ),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _event, _window, cx| {
                    if let Some(entry) = this
                        .notification_center
                        .notifications
                        .entries
                        .iter_mut()
                        .find(|entry| entry.id == id)
                    {
                        entry.status = WorkspaceNotificationStatus::Read;
                    }
                    this.recount_notifications();
                    cx.notify();
                }),
            )
            .into_any_element()
    }

    pub(in crate::workspace) fn render_empty_sessions_sidebar_content(
        &self,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.tokens.ui;
        div()
            .flex_1()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .px(px(self.tokens.metrics.empty_sidebar_padding_x))
            .text_color(rgb(theme.text_muted))
            .child(
                div()
                    .w_full()
                    .h(px(self.tokens.metrics.empty_sidebar_height))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .child(div().mb_3().child(Self::render_lucide_icon(
                        LucideIcon::Zap,
                        self.tokens.metrics.empty_sidebar_icon_size,
                        rgba((theme.text_muted << 8) | 0x4d),
                    )))
                    .child(
                        div()
                            .w_full()
                            .text_center()
                            .text_size(px(self.tokens.metrics.empty_sidebar_title_font_size))
                            .text_color(rgb(theme.text_muted))
                            // Empty-state guidance is interface chrome, not
                            // user data that should start a text selection.
                            .child(self.render_display_text_with_role(
                                SelectableTextRole::NonSelectable,
                                "sessions-sidebar-empty-title",
                                (),
                                self.i18n.t("sessions.tree.no_sessions"),
                                theme.text_muted,
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .mt_1()
                            .w_full()
                            .text_center()
                            .text_size(px(self.tokens.metrics.empty_sidebar_subtitle_font_size))
                            .text_color(rgb(theme.text_muted))
                            .child(self.render_display_text_with_role(
                                SelectableTextRole::NonSelectable,
                                "sessions-sidebar-empty-subtitle",
                                (),
                                self.i18n.t("sessions.tree.click_to_add"),
                                theme.text_muted,
                                cx,
                            )),
                    ),
            )
            .into_any_element()
    }
}

pub(in crate::workspace) fn notification_kind_label(
    kind: WorkspaceNotificationKind,
) -> &'static str {
    match kind {
        WorkspaceNotificationKind::Connection => "connection",
        WorkspaceNotificationKind::Security => "security",
        WorkspaceNotificationKind::Transfer => "transfer",
        WorkspaceNotificationKind::Update => "update",
        WorkspaceNotificationKind::Health => "health",
        WorkspaceNotificationKind::Plugin => "plugin",
        WorkspaceNotificationKind::Agent => "agent",
    }
}

pub(in crate::workspace) fn notification_sidebar_row_signatures(
    entries: &[WorkspaceNotificationEntry],
) -> Vec<u64> {
    entries
        .iter()
        .map(|entry| {
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            // The variable-height list must be invalidated when visible text or
            // read state changes, mirroring React keys plus prop updates in
            // Tauri's NotificationsPanel.
            std::hash::Hash::hash(&entry.id, &mut hasher);
            std::hash::Hash::hash(&(entry.status as u8), &mut hasher);
            std::hash::Hash::hash(&(entry.kind as u8), &mut hasher);
            std::hash::Hash::hash(&(entry.severity as u8), &mut hasher);
            std::hash::Hash::hash(&entry.title, &mut hasher);
            std::hash::Hash::hash(&entry.body, &mut hasher);
            match &entry.scope {
                WorkspaceNotificationScope::Global => {
                    std::hash::Hash::hash(&0u8, &mut hasher);
                }
                WorkspaceNotificationScope::Node(node_id) => {
                    std::hash::Hash::hash(&1u8, &mut hasher);
                    std::hash::Hash::hash(node_id, &mut hasher);
                }
                WorkspaceNotificationScope::Connection(connection_id) => {
                    std::hash::Hash::hash(&2u8, &mut hasher);
                    std::hash::Hash::hash(connection_id, &mut hasher);
                }
            }
            std::hash::Hasher::finish(&hasher)
        })
        .collect()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::workspace) enum SidebarActionKind {
    ClearInactiveSessions,
}

#[cfg(test)]
mod sidebar_resize_region_tests {
    use super::*;
    use std::{cell::Cell, rc::Rc};

    use gpui::{
        Context, CursorStyle, IntoElement, Modifiers, MouseButton, ParentElement, Point, Render,
        Styled, TestAppContext, Window, canvas, div, px, size,
    };

    struct SidebarSurfaceView(Entity<WorkspaceApp>);

    impl Render for SidebarSurfaceView {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.0.update(cx, |workspace, cx| {
                div()
                    .size_full()
                    .flex()
                    .child(workspace.render_context_activity_bar(window, cx))
                    .child(workspace.render_context_right_sidebar_region(window, cx))
            })
        }
    }

    #[gpui::test]
    fn sidebar_tints_reach_the_seams_without_exposing_wallpaper(cx: &mut TestAppContext) {
        let executable = std::env::current_exe().unwrap();
        let fixture_key = "OXIDELAB_SIDEBAR_SEAM_TEST_DIR";
        let Some(fixture_dir) = std::env::var_os(fixture_key) else {
            // Portable storage isolates the real workspace from user settings and plugins.
            let directory = tempfile::tempdir_in(executable.parent().unwrap()).unwrap();
            let child = directory.path().join(executable.file_name().unwrap());
            fs::hard_link(&executable, &child).unwrap();
            fs::write(directory.path().join("portable"), []).unwrap();
            let output = std::process::Command::new(child)
                .arg(cx.test_function_name().unwrap())
                .arg("--nocapture")
                .env(fixture_key, directory.path())
                .env_remove("APPIMAGE")
                .current_dir(directory.path())
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            return;
        };
        let settings_path = default_settings_path();
        assert!(settings_path.starts_with(PathBuf::from(fixture_dir)));
        let mut settings = SettingsStore::load_from_path(settings_path).unwrap();
        settings.settings_mut().ssh_config.auto_load_hosts = false;
        settings.settings_mut().onboarding_completed = true;
        settings.save().unwrap();
        cx.executor().allow_parking();
        let (view, cx) = cx.add_window_view(|window, cx| {
            SidebarSurfaceView(cx.new(|cx| {
                let mut workspace = WorkspaceApp::new(window, cx, None, None).unwrap();
                workspace.active_background.enabled = true;
                workspace.active_background.image = Some("seam-fixture.png".into());
                workspace.active_background.scope = oxideterm_settings::BackgroundScope::Window;
                workspace.render_policy.allow_background_images = true;
                workspace.tokens.ui.bg = 0x102030;
                workspace.tokens.metrics.sidebar_vibrancy_alpha = 0.5;
                workspace.sidebar_width = 300.0;
                workspace
            }))
        });
        cx.simulate_resize(size(px(800.0), px(600.0)));
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let activity_width = view.read_with(cx, |view, cx| {
            view.0.read(cx).tokens.metrics.activity_bar_width
        });
        cx.update(|window, _| {
            let tint: gpui::Hsla = rgba(0x10203080).into();
            let scale = window.scale_factor();
            let quads = window.painted_quads();
            for (left, right) in [(0.0, activity_width), (activity_width, 300.0)] {
                let body = quads
                    .iter()
                    .filter(|quad| {
                        quad.background.as_solid() == Some(tint)
                            && (quad.bounds.left().0 / scale - left).abs() < 0.01
                    })
                    .max_by(|a, b| {
                        a.bounds
                            .size
                            .height
                            .partial_cmp(&b.bounds.size.height)
                            .unwrap()
                    })
                    .expect("sidebar body tint");
                assert_eq!(
                    body.bounds.right().0 / scale,
                    right,
                    "the body must cover the border slot, not expose a bright wallpaper strip"
                );
            }
        });
    }

    struct TestContextSidebarChrome {
        total_width: f32,
        resize_started: Rc<Cell<bool>>,
        resize_moved: Rc<Cell<bool>>,
        resizing: bool,
    }

    struct TestLeftSidebarChrome {
        total_width: f32,
        resize_started: Rc<Cell<bool>>,
        hotzone_hovered: bool,
    }

    impl Render for TestLeftSidebarChrome {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let resize_started = self.resize_started.clone();
            div()
                .relative()
                .size_full()
                .child(
                    div()
                        .w(px(self.total_width))
                        .h_full()
                        .debug_selector(|| "left-frame".to_string())
                        // Simulate loaded sidebar content owning the full visible surface.
                        .child(div().absolute().size_full().occlude())
                        // Simulate a custom-painted child requesting a window-wide cursor.
                        .child(canvas(
                            |_, _, _| (),
                            |_, _, window, _| {
                                window.set_window_cursor_style(CursorStyle::Arrow);
                            },
                        )),
                )
                .child(
                    sidebar_resize_hotzone_chrome("left-hotzone-element", rgba(0x000000ff), true)
                        .left(px(sidebar_resize_hotzone_origin(self.total_width)))
                        .top_0()
                        .bottom_0()
                        .debug_selector(|| "left-hotzone".to_string())
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |_, _event, _window, _cx| {
                                resize_started.set(true);
                            }),
                        )
                        .on_hover(cx.listener(|this, hovered, _window, cx| {
                            if this.hotzone_hovered != *hovered {
                                this.hotzone_hovered = *hovered;
                                cx.notify();
                            }
                        })),
                )
                .when(self.hotzone_hovered, |root| {
                    root.child(canvas(
                        |_, _, _| (),
                        |_, _, window, _| {
                            // The resize handle must beat earlier window-wide cursor requests.
                            window.set_window_cursor_style(CursorStyle::ResizeColumn);
                        },
                    ))
                })
        }
    }

    impl Render for TestContextSidebarChrome {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let resize_started = self.resize_started.clone();
            let resize_moved = self.resize_moved.clone();
            let seam = f32::from(window.viewport_size().width) - self.total_width;
            div()
                .relative()
                .size_full()
                .flex()
                .justify_end()
                .child(
                    context_sidebar_frame_chrome(self.total_width)
                        .debug_selector(|| "context-frame".to_string())
                        .child(
                            context_sidebar_region_chrome()
                                .debug_selector(|| "context-region".to_string())
                                .child(
                                    div()
                                        .size_full()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        // Simulate loaded Host Tools content owning a blocking hitbox.
                                        .child(div().absolute().size_full().occlude())
                                        .child(
                                            div()
                                                .w_full()
                                                .min_w(px(0.0))
                                                .flex_none()
                                                .h(px(42.0))
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .px_3()
                                                .debug_selector(|| "context-titlebar".to_string())
                                                .child(
                                                    div()
                                                        .h_full()
                                                        .flex_1()
                                                        .min_w(px(0.0))
                                                        .debug_selector(|| {
                                                            "context-title-drag".to_string()
                                                        }),
                                                ),
                                        ),
                                ),
                        ),
                )
                .child(
                    sidebar_resize_hotzone_chrome(
                        "context-hotzone-element",
                        rgba(0x000000ff),
                        false,
                    )
                    .left(px(seam))
                    .top_0()
                    .bottom_0()
                    .debug_selector(|| "context-hotzone".to_string())
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _event, _window, cx| {
                            this.resizing = true;
                            resize_started.set(true);
                            cx.notify();
                        }),
                    ),
                )
                .when(self.resizing, |root| {
                    root.child(
                        div()
                            .absolute()
                            .size_full()
                            .occlude()
                            .on_mouse_move(cx.listener(
                                move |this, event: &MouseMoveEvent, window, cx| {
                                    // Root capture owns movement after the pointer leaves the hotzone.
                                    this.total_width = (f32::from(window.viewport_size().width)
                                        - f32::from(event.position.x))
                                    .max(0.0);
                                    resize_moved.set(true);
                                    cx.notify();
                                },
                            )),
                    )
                })
        }
    }

    pub(in crate::workspace) fn right_edge(bounds: &gpui::Bounds<gpui::Pixels>) -> f32 {
        f32::from(bounds.origin.x) + f32::from(bounds.size.width)
    }

    pub(in crate::workspace) fn assert_close(label: &str, actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() <= 0.5,
            "{label}: expected {expected}, got {actual}"
        );
    }

    #[gpui::test]
    pub(in crate::workspace) fn left_sidebar_resize_hotzone_overlays_loaded_content(
        cx: &mut TestAppContext,
    ) {
        let total_width = 280.0;
        let resize_started = Rc::new(Cell::new(false));
        let (_, cx) = cx.add_window_view(|_, _| TestLeftSidebarChrome {
            total_width,
            resize_started: resize_started.clone(),
            hotzone_hovered: false,
        });
        cx.simulate_resize(size(px(700.0), px(180.0)));
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
        });

        let frame = cx.debug_bounds("left-frame").expect("left frame bounds");
        let hotzone = cx
            .debug_bounds("left-hotzone")
            .expect("left hotzone bounds");
        assert_close("left frame width", f32::from(frame.size.width), total_width);
        assert_close(
            "left hotzone width",
            f32::from(hotzone.size.width),
            SIDEBAR_RESIZE_HOTZONE_WIDTH,
        );
        assert_close(
            "left hotzone ends before terminal content",
            right_edge(&hotzone),
            right_edge(&frame),
        );

        cx.simulate_mouse_down(
            Point::new(
                frame.origin.x + frame.size.width + px(0.5),
                frame.origin.y + px(20.0),
            ),
            MouseButton::Left,
            Modifiers::default(),
        );
        assert!(
            !resize_started.get(),
            "column zero must not start sidebar resize"
        );
        cx.simulate_mouse_move(
            Point::new(
                frame.origin.x + frame.size.width - px(3.0),
                frame.origin.y + px(20.0),
            ),
            None,
            Modifiers::default(),
        );
        assert_eq!(
            cx.update(|window, _cx| window.cursor_style_for_test()),
            CursorStyle::ResizeColumn,
            "hovering the left resize hotzone should apply the column-resize cursor"
        );
        cx.simulate_mouse_down(
            Point::new(
                frame.origin.x + frame.size.width - px(3.0),
                frame.origin.y + px(20.0),
            ),
            MouseButton::Left,
            Modifiers::default(),
        );
        assert!(
            resize_started.get(),
            "left resize hotzone should receive mouse down above loaded content"
        );
    }

    #[gpui::test]
    pub(in crate::workspace) fn context_sidebar_resize_hotzone_has_no_gap_after_content_load(
        cx: &mut TestAppContext,
    ) {
        let total_width = 620.0;
        let resize_started = Rc::new(Cell::new(false));
        let resize_moved = Rc::new(Cell::new(false));

        let (_, cx) = cx.add_window_view(|_, _| TestContextSidebarChrome {
            total_width,
            resize_started: resize_started.clone(),
            resize_moved: resize_moved.clone(),
            resizing: false,
        });
        cx.simulate_resize(size(px(700.0), px(180.0)));
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
        });

        let frame = cx.debug_bounds("context-frame").expect("frame bounds");
        let region = cx.debug_bounds("context-region").expect("region bounds");
        let titlebar = cx
            .debug_bounds("context-titlebar")
            .expect("titlebar bounds");
        let hotzone = cx.debug_bounds("context-hotzone").expect("hotzone bounds");

        assert_close("frame width", f32::from(frame.size.width), total_width);
        assert_close(
            "region origin",
            f32::from(region.origin.x) - f32::from(frame.origin.x),
            0.0,
        );
        assert_close("region width", f32::from(region.size.width), total_width);
        assert_close(
            "titlebar width",
            f32::from(titlebar.size.width),
            f32::from(region.size.width),
        );

        assert_close(
            "hotzone origin",
            f32::from(hotzone.origin.x) - f32::from(frame.origin.x),
            0.0,
        );
        assert_close(
            "hotzone width",
            f32::from(hotzone.size.width),
            SIDEBAR_RESIZE_HOTZONE_WIDTH,
        );

        cx.simulate_mouse_down(
            Point::new(frame.origin.x - px(0.5), frame.origin.y + px(20.0)),
            MouseButton::Left,
            Modifiers::default(),
        );
        assert!(
            !resize_started.get(),
            "terminal edge must not start sidebar resize"
        );
        cx.simulate_mouse_move(
            Point::new(frame.origin.x + px(3.0), frame.origin.y + px(20.0)),
            None,
            Modifiers::default(),
        );
        assert_eq!(
            cx.update(|window, _cx| window.cursor_style_for_test()),
            CursorStyle::ResizeColumn,
            "hovering the context-sidebar hotzone should apply the column-resize cursor"
        );
        cx.simulate_mouse_down(
            Point::new(frame.origin.x + px(3.0), frame.origin.y + px(20.0)),
            MouseButton::Left,
            Modifiers::default(),
        );
        assert!(
            resize_started.get(),
            "frame-local resize hotzone should receive mouse down above loaded content"
        );
        cx.simulate_mouse_move(
            Point::new(frame.origin.x - px(40.0), frame.origin.y + px(20.0)),
            Some(MouseButton::Left),
            Modifiers::default(),
        );
        assert!(
            resize_moved.get(),
            "root capture should continue the frame-local hotzone drag"
        );
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
        });
        let resized_frame = cx
            .debug_bounds("context-frame")
            .expect("resized frame bounds");
        assert_close(
            "resized frame width",
            f32::from(resized_frame.size.width),
            660.0,
        );
    }
}
