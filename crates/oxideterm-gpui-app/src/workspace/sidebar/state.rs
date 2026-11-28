use super::*;

const SIDEBAR_VIEWPORT_MIN_WIDTH_RATIO: f32 = 0.16;
const SIDEBAR_VIEWPORT_MAX_WIDTH_RATIO: f32 = 0.45;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::workspace) struct ResponsiveSidebarWidthBounds {
    pub min: f32,
    pub max: f32,
}

pub(in crate::workspace) fn responsive_sidebar_width_bounds(
    viewport_width: f32,
    absolute_min_width: f32,
    absolute_max_width: f32,
) -> ResponsiveSidebarWidthBounds {
    // Relative limits let wide windows use their available space, while the
    // absolute limits preserve usable controls on ordinary and compact windows.
    let viewport_width = viewport_width.max(0.0);
    let min = absolute_min_width.max(viewport_width * SIDEBAR_VIEWPORT_MIN_WIDTH_RATIO);
    let max = absolute_max_width
        .max(viewport_width * SIDEBAR_VIEWPORT_MAX_WIDTH_RATIO)
        .min(viewport_width.max(min))
        .max(min);
    ResponsiveSidebarWidthBounds { min, max }
}

pub(in crate::workspace) fn clamp_responsive_sidebar_width(
    width: f32,
    viewport_width: f32,
    absolute_min_width: f32,
    absolute_max_width: f32,
) -> f32 {
    let bounds =
        responsive_sidebar_width_bounds(viewport_width, absolute_min_width, absolute_max_width);
    width.clamp(bounds.min, bounds.max)
}

pub(in crate::workspace) fn context_sidebar_collapse_pending(raw_width: f32) -> bool {
    // Compare the requested width, not the clamped one: once the drawer sits at
    // its floor every further pointer move looks identical, so only the raw
    // request can tell "held at the minimum" from "dragged far past it".
    raw_width <= CONTEXT_SIDEBAR_COLLAPSE_WIDTH
}

fn context_sidebar_dragged_past_minimum(
    raw_width: f32,
    bounds: ResponsiveSidebarWidthBounds,
) -> bool {
    // The clamp hides the whole stretch between the floor and the collapse
    // target, so the drawer dims as soon as the pointer crosses the floor and
    // the user can tell the extra travel is doing something.
    raw_width < bounds.min
}

fn should_collapse_context_sidebar_panel(
    sidebar_visible: bool,
    active_panel: ContextSidebarPanel,
    requested_panel: ContextSidebarPanel,
) -> bool {
    sidebar_visible && active_panel == requested_panel
}

fn embedded_sftp_session_fraction(cursor_y: f32, split_top: f32, split_height: f32) -> f32 {
    ((cursor_y - split_top) / split_height.max(1.0))
        .clamp(EMBEDDED_SFTP_MIN_SESSION_FRACTION, EMBEDDED_SFTP_MAX_SESSION_FRACTION)
}

pub(in crate::workspace) fn context_sidebar_panel_visible(
    sidebar_collapsed: bool,
    zen_mode: bool,
    ai_enabled: bool,
    active_panel: ContextSidebarPanel,
) -> bool {
    if sidebar_collapsed || zen_mode {
        return false;
    }

    // Non-AI panels share the companion sidebar shell, but their visibility must
    // remain independent from the optional AI feature.
    match active_panel {
        ContextSidebarPanel::Assistant => ai_enabled,
        ContextSidebarPanel::Sessions
        | ContextSidebarPanel::Connections
        | ContextSidebarPanel::HostTools
        | ContextSidebarPanel::PluginPanel => true,
    }
}

impl WorkspaceApp {
    pub(in crate::workspace) fn set_sidebar_collapsed_with_motion(
        &mut self,
        collapsed: bool,
        cx: &mut Context<Self>,
    ) {
        self.sidebar_motion.retarget(if collapsed {
            0.0
        } else {
            self.sidebar_panel_width()
        });
        self.sidebar_collapsed = collapsed;
        self.sidebar_motion_generation = self.sidebar_motion_generation.wrapping_add(1);
        let generation = self.sidebar_motion_generation;
        if !collapsed {
            self.sidebar_rendered = true;
            return;
        }
        if !self.tokens.motion.enabled || !self.tokens.motion.spatial_enabled {
            self.sidebar_motion.settle(0.0);
            self.sidebar_rendered = false;
            return;
        }
        let delay = oxideterm_gpui_ui::motion::duration(
            &self.tokens,
            oxideterm_gpui_ui::motion::MotionDuration::Control,
        );
        // Keep the panel mounted until its closing transition completes.
        cx.spawn(async move |weak, cx| {
            Timer::after(delay).await;
            let _ = weak.update(cx, |this, cx| {
                if this.sidebar_collapsed && this.sidebar_motion_generation == generation {
                    this.sidebar_rendered = false;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn set_context_sidebar_rendered_with_motion(&mut self, visible: bool, cx: &mut Context<Self>) {
        self.context_sidebar_motion.retarget(if visible {
            self.ai_entity.read(cx).chat_ui().sidebar_width
        } else {
            0.0
        });
        self.context_sidebar_motion_generation =
            self.context_sidebar_motion_generation.wrapping_add(1);
        let generation = self.context_sidebar_motion_generation;
        if visible {
            self.context_sidebar_rendered = true;
            return;
        }
        if !self.tokens.motion.enabled || !self.tokens.motion.spatial_enabled {
            self.context_sidebar_motion.settle(0.0);
            self.context_sidebar_rendered = false;
            return;
        }
        let delay = oxideterm_gpui_ui::motion::duration(
            &self.tokens,
            oxideterm_gpui_ui::motion::MotionDuration::Control,
        );
        // Delayed unmount makes the right sidebar's collapse animation observable.
        cx.spawn(async move |weak, cx| {
            Timer::after(delay).await;
            let _ = weak.update(cx, |this, cx| {
                if !this.context_sidebar_visible()
                    && this.context_sidebar_motion_generation == generation
                {
                    this.context_sidebar_rendered = false;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(in crate::workspace) fn persist_sidebar_settings(&mut self, cx: &mut Context<Self>) {
        self.settings_store.settings_mut().sidebar_ui.collapsed = self.sidebar_collapsed;
        self.settings_store.settings_mut().sidebar_ui.width = self.sidebar_width.round() as i64;
        self.settings_store.settings_mut().sidebar_ui.active_section = self
            .effective_sidebar_panel_section()
            .as_settings_key()
            .to_string();
        self.persist_sidebar_settings_store(cx);
    }

    fn persist_sidebar_settings_store(&mut self, cx: &mut Context<Self>) {
        if self.settings_store.save().is_ok() {
            // Internal writes advance the Entity-owned watcher before its next tick.
            self.settings_workspace.update(cx, |settings, _cx| {
                settings.acknowledge_external_store_state()
            });
        }
    }

    pub(in crate::workspace) fn ai_sidebar_visible(&self) -> bool {
        self.context_sidebar_visible()
            && self.active_context_sidebar_panel == ContextSidebarPanel::Assistant
            && self.settings_store.settings().ai.enabled
    }

    pub(in crate::workspace) fn context_sidebar_visible(&self) -> bool {
        let settings = self.settings_store.settings();
        context_sidebar_panel_visible(
            settings.sidebar_ui.ai_sidebar_collapsed,
            settings.sidebar_ui.zen_mode,
            settings.ai.enabled,
            self.active_context_sidebar_panel,
        )
    }

    pub(in crate::workspace) fn active_sessions_sidebar_visible(&self) -> bool {
        self.context_sidebar_visible()
            && self.active_context_sidebar_panel == ContextSidebarPanel::Sessions
    }

    pub(in crate::workspace) fn context_sidebar_occupied_width(&self, cx: &App) -> f32 {
        if self.settings_store.settings().sidebar_ui.zen_mode {
            return 0.0;
        }
        self.tokens.metrics.activity_bar_width
            + if self.context_sidebar_visible() {
                self.ai_entity.read(cx).chat_ui().sidebar_width
            } else {
                0.0
            }
    }

    pub(in crate::workspace) fn set_sidebar_section(
        &mut self,
        section: SidebarSection,
        cx: &mut Context<Self>,
    ) {
        self.clear_ai_sidebar_keyboard_focus(cx);
        self.active_sidebar_section = section;
        if self.sidebar_collapsed {
            self.set_sidebar_collapsed_with_motion(false, cx);
        }
        self.persist_sidebar_settings(cx);
        cx.notify();
    }

    pub(in crate::workspace) fn sidebar_panel_width(&self) -> f32 {
        (self.sidebar_width - self.tokens.metrics.activity_bar_width).max(0.0)
    }

    pub(in crate::workspace) fn set_sidebar_width(
        &mut self,
        width: f32,
        viewport_width: f32,
        cx: &mut Context<Self>,
    ) -> bool {
        let next_width = clamp_responsive_sidebar_width(
            width,
            viewport_width,
            self.tokens.metrics.sidebar_min_width,
            self.tokens.metrics.sidebar_max_width,
        );
        if (next_width - self.sidebar_width).abs() < f32::EPSILON {
            return false;
        }
        // Resize mousemove is a high-frequency root-capture path. Repaint only
        // when the clamped browser-style sidebar width actually changes.
        self.sidebar_width = next_width;
        self.sidebar_motion.settle(self.sidebar_panel_width());
        cx.notify();
        true
    }

    #[allow(dead_code)]
    pub(in crate::workspace) fn start_sidebar_resize(
        &mut self,
        event: &MouseDownEvent,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let was_resizing = self.sidebar_resizing;
        self.sidebar_motion_generation = self.sidebar_motion_generation.wrapping_add(1);
        self.sidebar_resizing = true;
        let viewport_width = f32::from(window.viewport_size().width);
        let width_changed = self.set_sidebar_width(
            self.sidebar_width_from_cursor(event.position.x, window),
            viewport_width,
            cx,
        );
        self.sidebar_motion.settle(self.sidebar_panel_width());
        if !was_resizing && !width_changed {
            cx.notify();
        }
    }

    pub(in crate::workspace) fn update_sidebar_resize(
        &mut self,
        event: &MouseMoveEvent,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if !self.sidebar_resizing {
            return;
        }
        if !event.dragging() {
            // Browser resize handles release as soon as the platform reports
            // the button is no longer down, even if GPUI missed mouse-up.
            self.finish_sidebar_resize(cx);
            return;
        }
        // Match the AI sidebar: root-level movement owns the captured drag,
        // and the visible width is derived from the current window cursor.
        self.set_sidebar_width(
            self.sidebar_width_from_cursor(event.position.x, window),
            f32::from(window.viewport_size().width),
            cx,
        );
    }

    pub(in crate::workspace) fn finish_sidebar_resize(&mut self, cx: &mut Context<Self>) {
        if self.sidebar_resizing {
            self.sidebar_resizing = false;
            self.persist_sidebar_settings(cx);
            cx.notify();
        }
    }

    pub(in crate::workspace) fn record_embedded_sftp_sidebar_split_bounds(
        &mut self,
        bounds: Bounds<Pixels>,
        cx: &mut Context<Self>,
    ) {
        if self.embedded_sftp_sidebar_split_bounds == Some(bounds) {
            return;
        }
        // Prepaint may run repeatedly for the same layout. Only a real geometry
        // change should invalidate the drawer and its pointer coordinate space.
        self.embedded_sftp_sidebar_split_bounds = Some(bounds);
        cx.notify();
    }

    pub(in crate::workspace) fn start_embedded_sftp_sidebar_resize(
        &mut self,
        event: &MouseDownEvent,
        cx: &mut Context<Self>,
    ) {
        self.embedded_sftp_sidebar_resizing = true;
        self.set_embedded_sftp_sidebar_fraction(event.position.y, cx);
    }

    pub(in crate::workspace) fn update_embedded_sftp_sidebar_resize(
        &mut self,
        event: &MouseMoveEvent,
        cx: &mut Context<Self>,
    ) {
        if !self.embedded_sftp_sidebar_resizing {
            return;
        }
        if !event.dragging() {
            // End capture when the platform no longer reports a pressed mouse
            // button, even if the splitter missed the corresponding mouse-up.
            self.finish_embedded_sftp_sidebar_resize(cx);
            return;
        }
        self.set_embedded_sftp_sidebar_fraction(event.position.y, cx);
    }

    pub(in crate::workspace) fn finish_embedded_sftp_sidebar_resize(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        if !self.embedded_sftp_sidebar_resizing {
            return;
        }
        self.embedded_sftp_sidebar_resizing = false;
        self.persist_sidebar_settings_store(cx);
        cx.notify();
    }

    fn set_embedded_sftp_sidebar_fraction(&mut self, cursor_y: Pixels, cx: &mut Context<Self>) {
        let Some(bounds) = self.embedded_sftp_sidebar_split_bounds else {
            return;
        };
        // Mouse positions and prepaint bounds share window coordinates. Measure
        // against the actual split instead of assuming which drawer rows exist.
        let fraction = embedded_sftp_session_fraction(
            f32::from(cursor_y),
            f32::from(bounds.origin.y),
            f32::from(bounds.size.height),
        );
        let current = self.settings_store.settings().sftp.sidebar_session_fraction;
        if (current - fraction).abs() < f32::EPSILON {
            return;
        }
        self.settings_store
            .settings_mut()
            .sftp
            .sidebar_session_fraction = fraction;
        cx.notify();
    }

    pub(in crate::workspace) fn sidebar_width_from_cursor(
        &self,
        cursor_x: Pixels,
        window: &Window,
    ) -> f32 {
        let viewport_width = f32::from(window.viewport_size().width);
        clamp_responsive_sidebar_width(
            f32::from(cursor_x),
            viewport_width,
            self.tokens.metrics.sidebar_min_width,
            self.tokens.metrics.sidebar_max_width,
        )
    }

    pub(in crate::workspace) fn toggle_ai_sidebar(&mut self, cx: &mut Context<Self>) -> bool {
        self.toggle_context_sidebar_panel(ContextSidebarPanel::Assistant, cx)
    }

    pub(in crate::workspace) fn toggle_context_sidebar_panel(
        &mut self,
        panel: ContextSidebarPanel,
        cx: &mut Context<Self>,
    ) -> bool {
        // The pinned drawer mirrors an ordinary toggle; unpinned hover previews
        // are opened without collapsing on re-click.
        if self.context_sidebar_pinned
            && should_collapse_context_sidebar_panel(
                self.context_sidebar_visible(),
                self.active_context_sidebar_panel,
                panel,
            )
        {
            self.collapse_context_sidebar(cx);
            return true;
        }
        self.open_context_sidebar_panel(panel, cx)
    }

    pub(in crate::workspace) fn open_context_sidebar_panel(
        &mut self,
        panel: ContextSidebarPanel,
        cx: &mut Context<Self>,
    ) -> bool {
        if panel == ContextSidebarPanel::Assistant && !self.settings_store.settings().ai.enabled {
            return false;
        }
        if panel == ContextSidebarPanel::HostTools {
            let tools = self.enabled_context_sidebar_tools();
            let Some(&first_tool) = tools.first() else {
                return false;
            };
            if !tools.contains(&self.host_tools.read(cx).active_tool()) {
                self.host_tools.update(cx, |host_tools, cx| {
                    host_tools.select_sidebar_tool(first_tool, cx);
                });
            }
        }

        self.active_context_sidebar_panel = panel;
        self.context_sidebar_pinned = true;
        if panel != ContextSidebarPanel::Sessions {
            // Leaving the owning surface ends only its pointer gesture; the
            // embedded SFTP consumer and node-owned connection stay alive.
            self.finish_embedded_sftp_sidebar_resize(cx);
        }
        self.settings_store
            .settings_mut()
            .sidebar_ui
            .ai_sidebar_collapsed = false;
        self.set_context_sidebar_rendered_with_motion(true, cx);
        if panel == ContextSidebarPanel::Assistant {
            self.ensure_ai_chat_initialized(cx);
            self.bootstrap_ai_mcp_registry(cx);
        } else {
            // Non-AI context panels share the old right-sidebar shell, but must
            // not keep AI-specific focus or floating popovers alive.
            self.close_ai_sidebar_popovers(cx);
        }
        if panel == ContextSidebarPanel::PluginPanel {
            // Plugin panel schemas and their host runtime are owned by the
            // plugin entity, so the drawer must start it before rendering.
            self.bootstrap_native_plugin_runtime(cx);
        }
        self.sync_host_tools_lifecycle(panel == ContextSidebarPanel::HostTools, cx);
        if panel == ContextSidebarPanel::Sessions {
            self.activate_embedded_sftp_sidebar_if_visible(cx);
        }
        if panel == ContextSidebarPanel::Connections {
            self.refresh_session_manager_ssh_config_hosts(cx);
        }
        self.clear_ai_sidebar_keyboard_focus(cx);
        self.persist_sidebar_settings_store(cx);
        cx.notify();
        true
    }

    pub(in crate::workspace) fn collapse_context_sidebar(&mut self, cx: &mut Context<Self>) {
        self.context_sidebar_pinned = false;
        self.finish_embedded_sftp_sidebar_resize(cx);
        self.settings_store
            .settings_mut()
            .sidebar_ui
            .ai_sidebar_collapsed = true;
        self.set_context_sidebar_rendered_with_motion(false, cx);
        self.ai_entity.update(cx, |ai, _cx| {
            ai.set_chat_sidebar_resizing(false);
        });
        self.sidebar_resize_hotzone_hovered = false;
        self.sync_host_tools_lifecycle(false, cx);
        self.clear_ai_sidebar_keyboard_focus(cx);
        self.close_ai_sidebar_popovers(cx);
        self.persist_sidebar_settings_store(cx);
        cx.notify();
    }

    pub(in crate::workspace) fn toggle_main_window_pin(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.main_window_pinned = !self.main_window_pinned;
        window.set_always_on_top(self.main_window_pinned);
        cx.notify();
    }

    pub(in crate::workspace) fn toggle_context_sidebar_panel_pin(
        &mut self,
        panel: ContextSidebarPanel,
        cx: &mut Context<Self>,
    ) {
        let is_current =
            self.context_sidebar_visible() && self.active_context_sidebar_panel == panel;
        if is_current && self.context_sidebar_pinned {
            self.context_sidebar_pinned = false;
            self.apply_context_sidebar_hover_update(cx);
            cx.notify();
        } else {
            self.open_context_sidebar_panel(panel, cx);
        }
    }

    pub(in crate::workspace) fn toggle_context_host_tool_pin(
        &mut self,
        tool: ContextSidebarTool,
        cx: &mut Context<Self>,
    ) {
        self.context_tools_menu = None;
        self.clear_all_workspace_tooltips(cx);
        let is_current = self.context_sidebar_visible()
            && self.active_context_sidebar_panel == ContextSidebarPanel::HostTools
            && self.host_tools.read(cx).active_tool() == tool;

        if is_current && self.context_sidebar_pinned {
            self.context_sidebar_pinned = false;
            self.apply_context_sidebar_hover_update(cx);
            cx.notify();
        } else {
            self.host_tools.update(cx, |ht, cx| {
                ht.select_sidebar_tool(tool, cx);
            });
            self.open_context_sidebar_panel(ContextSidebarPanel::HostTools, cx);
        }
    }

    pub(in crate::workspace) fn set_context_sidebar_activity_bar_hovered(
        &mut self,
        hovered: bool,
        cx: &mut Context<Self>,
    ) {
        if self.context_sidebar_activity_bar_hovered == hovered {
            return;
        }
        self.context_sidebar_activity_bar_hovered = hovered;
        self.apply_context_sidebar_hover_update(cx);
    }

    pub(in crate::workspace) fn set_context_sidebar_activity_hovered(
        &mut self,
        panel: Option<ContextSidebarPanel>,
        cx: &mut Context<Self>,
    ) {
        if self.context_sidebar_activity_hover_panel == panel {
            return;
        }
        self.context_sidebar_activity_hover_panel = panel;
        self.apply_context_sidebar_hover_update(cx);
    }

    pub(in crate::workspace) fn set_context_sidebar_drawer_hovered(
        &mut self,
        hovered: bool,
        cx: &mut Context<Self>,
    ) {
        if self.context_sidebar_drawer_hovered == hovered {
            return;
        }
        self.context_sidebar_drawer_hovered = hovered;
        self.apply_context_sidebar_hover_update(cx);
    }

    fn context_sidebar_hover_active(&self, cx: &App) -> bool {
        let sm = self.session_manager.read(cx);
        let session_manager_menu_active = sm.row_action_menu.is_some()
            || sm.view_mode_menu_open
            || sm.sort_menu_open
            || sm.show_batch_move
            || sm.delete_confirm.is_some()
            || sm.group_editor.is_some()
            || sm.oxide_import_dialog.is_some()
            || sm.oxide_export_dialog.is_some();

        self.context_sidebar_activity_bar_hovered
            || self.context_sidebar_activity_hover_panel.is_some()
            || self.context_sidebar_drawer_hovered
            || session_manager_menu_active
            || self.session_sort_menu_open
            || self.context_tools_menu.is_some()
    }

    fn apply_context_sidebar_hover_update(&mut self, cx: &mut Context<Self>) {
        if self.context_sidebar_pinned {
            return;
        }
        let visible = self.context_sidebar_visible();
        if self.context_sidebar_hover_active(cx) {
            self.context_sidebar_hover_generation =
                self.context_sidebar_hover_generation.wrapping_add(1);
            if let Some(panel) = self.context_sidebar_activity_hover_panel {
                if !visible {
                    self.active_context_sidebar_panel = panel;
                    self.set_context_sidebar_transient_visible(true, cx);
                } else if self.active_context_sidebar_panel != panel {
                    self.active_context_sidebar_panel = panel;
                    cx.notify();
                }
            }
        } else if visible && !self.context_sidebar_pinned {
            self.context_sidebar_hover_generation =
                self.context_sidebar_hover_generation.wrapping_add(1);
            let generation = self.context_sidebar_hover_generation;
            cx.spawn(async move |weak, cx| {
                Timer::after(std::time::Duration::from_millis(200)).await;
                let _ = weak.update(cx, |this, cx| {
                    if this.context_sidebar_hover_generation == generation
                        && !this.context_sidebar_hover_active(cx)
                        && !this.context_sidebar_pinned
                        && this.context_sidebar_visible()
                    {
                        this.set_context_sidebar_transient_visible(false, cx);
                    }
                });
            })
            .detach();
        }
    }

    pub(in crate::workspace) fn handle_workspace_mouse_leave(&mut self, cx: &mut Context<Self>) {
        if self.context_sidebar_activity_bar_hovered
            || self.context_sidebar_activity_hover_panel.is_some()
            || self.context_sidebar_drawer_hovered
        {
            self.context_sidebar_activity_bar_hovered = false;
            self.context_sidebar_activity_hover_panel = None;
            self.context_sidebar_drawer_hovered = false;
            self.sidebar_resize_hotzone_hovered = false;
            self.apply_context_sidebar_hover_update(cx);
        }
    }

    pub(in crate::workspace) fn check_context_sidebar_boundary_on_mouse_move(
        &mut self,
        cursor_x: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if self.context_sidebar_pinned {
            return;
        }
        let visible = self.context_sidebar_visible();
        let activity_width = self.tokens.metrics.activity_bar_width;
        let right_seam = f32::from(window.viewport_size().width)
            - if visible {
                self.ai_entity.read(cx).chat_ui().sidebar_width + activity_width
            } else {
                activity_width
            };

        if cursor_x < right_seam
            && (self.context_sidebar_activity_bar_hovered
                || self.context_sidebar_activity_hover_panel.is_some()
                || self.context_sidebar_drawer_hovered)
        {
            self.context_sidebar_activity_bar_hovered = false;
            self.context_sidebar_activity_hover_panel = None;
            self.context_sidebar_drawer_hovered = false;
            self.apply_context_sidebar_hover_update(cx);
        }
    }

    fn set_context_sidebar_transient_visible(&mut self, visible: bool, cx: &mut Context<Self>) {
        if !visible {
            self.sidebar_resize_hotzone_hovered = false;
        }
        self.settings_store
            .settings_mut()
            .sidebar_ui
            .ai_sidebar_collapsed = !visible;
        self.set_context_sidebar_rendered_with_motion(visible, cx);
        cx.notify();
    }

    pub(in crate::workspace) fn set_ai_sidebar_width(
        &mut self,
        width: f32,
        viewport_width: f32,
        cx: &mut Context<Self>,
    ) -> bool {
        let bounds = responsive_sidebar_width_bounds(
            viewport_width,
            AI_SIDEBAR_ABSOLUTE_MIN_WIDTH,
            AI_SIDEBAR_ABSOLUTE_MAX_WIDTH,
        );
        // Keep the unclamped request so the release can tell "held at the
        // narrowest allowed width" from "dragged far past it".
        let pending_collapse = context_sidebar_collapse_pending(width);
        let past_minimum = context_sidebar_dragged_past_minimum(width, bounds);
        let pending_changed = self.context_sidebar_pending_collapse != pending_collapse
            || self.context_sidebar_dragged_past_minimum != past_minimum;
        self.context_sidebar_pending_collapse = pending_collapse;
        self.context_sidebar_dragged_past_minimum = past_minimum;
        let next_width = width.clamp(bounds.min, bounds.max);
        let width_changed =
            (next_width - self.ai_entity.read(cx).chat_ui().sidebar_width).abs() >= f32::EPSILON;
        if !width_changed && !pending_changed {
            // Same repaint contract as the main sidebar: pointer capture may keep
            // sending moves after the width is clamped at a boundary, so only a
            // width change or a collapse-threshold crossing repaints.
            return false;
        }
        if width_changed {
            self.ai_entity.update(cx, |ai, _cx| {
                ai.set_chat_sidebar_width(next_width);
            });
            self.context_sidebar_motion.settle(next_width);
        }
        cx.notify();
        true
    }

    pub(in crate::workspace) fn start_ai_sidebar_resize(
        &mut self,
        event: &MouseDownEvent,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let was_resizing = self.ai_entity.read(cx).chat_ui().sidebar_resizing;
        self.context_sidebar_motion_generation =
            self.context_sidebar_motion_generation.wrapping_add(1);
        // A new gesture starts from the drawer's current, legal width, so it can
        // never inherit an unspent collapse from the previous drag.
        self.context_sidebar_pending_collapse = false;
        self.context_sidebar_dragged_past_minimum = false;
        self.ai_entity.update(cx, |ai, _cx| {
            ai.set_chat_sidebar_resizing(true);
        });
        // Mirror the browser sidebar: the first press updates the width from
        // the pointer position so a resize drag is visible before the next move.
        let width_changed = self.set_ai_sidebar_width(
            self.ai_sidebar_width_from_cursor(event.position.x, window),
            f32::from(window.viewport_size().width),
            cx,
        );
        self.context_sidebar_motion
            .settle(self.ai_entity.read(cx).chat_ui().sidebar_width);
        if !was_resizing && !width_changed {
            cx.notify();
        }
    }

    pub(in crate::workspace) fn update_ai_sidebar_resize(
        &mut self,
        event: &MouseMoveEvent,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if !self.ai_entity.read(cx).chat_ui().sidebar_resizing {
            return;
        }
        if !event.dragging() {
            // Keep both sidebars on the same release contract: a missed
            // mouse-up cannot leave the resize state latched.
            self.finish_ai_sidebar_resize(cx);
            return;
        }
        // Continue from the root capture even after the pointer leaves the AI
        // sidebar edge, matching browser resize handles.
        self.set_ai_sidebar_width(
            self.ai_sidebar_width_from_cursor(event.position.x, window),
            f32::from(window.viewport_size().width),
            cx,
        );
    }

    pub(in crate::workspace) fn finish_ai_sidebar_resize(&mut self, cx: &mut Context<Self>) {
        if self.ai_entity.read(cx).chat_ui().sidebar_resizing {
            let collapse = self.context_sidebar_pending_collapse;
            self.context_sidebar_pending_collapse = false;
            self.context_sidebar_dragged_past_minimum = false;
            let sidebar_width = self
                .ai_entity
                .update(cx, |ai, _cx| ai.finish_chat_sidebar_resize());
            // Persist the legal width even when the gesture ends in a collapse, so
            // reopening the drawer returns to the width the user last chose.
            self.settings_store
                .settings_mut()
                .sidebar_ui
                .ai_sidebar_width = sidebar_width.round() as i64;
            if collapse {
                // Collapsing owns its own settings write and repaint, which now
                // also carries the width recorded above.
                self.collapse_context_sidebar(cx);
                return;
            }
            self.persist_sidebar_settings_store(cx);
            cx.notify();
        }
    }

    pub(in crate::workspace) fn ai_sidebar_width_from_cursor(
        &self,
        cursor_x: Pixels,
        window: &Window,
    ) -> f32 {
        // Pointer events use the current drawable area's coordinate space.
        // On Windows, inner_window_bounds() reports the restore bounds while
        // maximized, which would clamp every resize update to the same limit.
        let viewport_width = f32::from(window.viewport_size().width);
        ai_sidebar_width_from_cursor_value(
            f32::from(cursor_x),
            viewport_width,
            self.tokens.metrics.activity_bar_width,
        )
    }

    pub(in crate::workspace) fn clamp_sidebar_widths_to_viewport(
        &mut self,
        viewport_width: f32,
        cx: &mut Context<Self>,
    ) {
        let primary_width = clamp_responsive_sidebar_width(
            self.sidebar_width,
            viewport_width,
            self.tokens.metrics.sidebar_min_width,
            self.tokens.metrics.sidebar_max_width,
        );
        let context_width = clamp_responsive_sidebar_width(
            self.ai_entity.read(cx).chat_ui().sidebar_width,
            viewport_width,
            AI_SIDEBAR_ABSOLUTE_MIN_WIDTH,
            AI_SIDEBAR_ABSOLUTE_MAX_WIDTH,
        );
        let primary_changed = (primary_width - self.sidebar_width).abs() >= f32::EPSILON;
        let context_changed =
            (context_width - self.ai_entity.read(cx).chat_ui().sidebar_width).abs() >= f32::EPSILON;
        if !primary_changed && !context_changed {
            return;
        }
        // Window resizes update effective widths without persisting a synthetic
        // user resize; persistence remains owned by completed drag gestures.
        self.sidebar_width = primary_width;
        if primary_changed {
            self.sidebar_motion.settle(if self.sidebar_collapsed {
                0.0
            } else {
                self.sidebar_panel_width()
            });
        }
        if context_changed {
            self.ai_entity.update(cx, |ai, _cx| {
                ai.set_chat_sidebar_width(context_width);
            });
            self.context_sidebar_motion
                .settle(if self.context_sidebar_visible() {
                    context_width
                } else {
                    0.0
                });
        }
        cx.notify();
    }
}

pub(in crate::workspace) fn ai_sidebar_width_from_cursor_value(
    cursor_x: f32,
    viewport_width: f32,
    activity_bar_width: f32,
) -> f32 {
    // The context sidebar ends at the right activity rail, so dragging left must
    // increase width and dragging right must decrease width. Keep this math in
    // a pure helper so regressions do not require constructing a GPUI Window.
    //
    // The result stays unclamped: the resize owner compares it against the
    // collapse target, and clamping here would erase every request below the
    // drawer's minimum before that comparison could see it.
    viewport_width - activity_bar_width - cursor_x
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestAppContext;

    struct ContextSidebarView(Entity<WorkspaceApp>);

    impl Render for ContextSidebarView {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.0.update(cx, |workspace, cx| {
                workspace.render_context_right_sidebar_region(window, cx)
            })
        }
    }

    #[gpui::test]
    fn sessions_drawer_toggles_without_ai_and_preserves_shared_consumers(
        cx: &mut TestAppContext,
    ) {
        let executable = std::env::current_exe().unwrap();
        let fixture_key = "OXIDELAB_SESSIONS_DRAWER_TEST_DIR";
        let Some(fixture_dir) = std::env::var_os(fixture_key) else {
            // Workspace storage is process-wide; a portable child keeps user data untouched.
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
        settings.settings_mut().ai.enabled = false;
        // Simulate a previous session that quit with the context drawer expanded.
        settings.settings_mut().sidebar_ui.ai_sidebar_collapsed = false;
        settings.save().unwrap();

        let (_view, cx) = cx.add_window_view(|window, cx| {
            ContextSidebarView(cx.new(|cx| WorkspaceApp::new(window, cx, None, None).unwrap()))
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let workspace = _view.read_with(cx, |view, _| view.0.clone());
        let (registry, router, node_id) = workspace.read_with(cx, |workspace, _| {
            let node_id = NodeId::new("drawer-lifecycle-fixture");
            workspace.node_router.upsert_node(
                node_id.clone(),
                SshConfig {
                    host: "drawer.example.test".into(),
                    username: "test-user".into(),
                    ..SshConfig::default()
                },
            );
            (
                workspace.ssh_registry.clone(),
                workspace.node_router.clone(),
                node_id,
            )
        });
        let terminal = ConnectionConsumer::Terminal("drawer-fixture-terminal".into());
        let sftp = ConnectionConsumer::Sftp("drawer-fixture-sftp".into());
        let handle = registry.acquire(
            SshConfig {
                host: "drawer.example.test".into(),
                username: "test-user".into(),
                ..SshConfig::default()
            },
            terminal.clone(),
        );
        registry.acquire_consumer_for_connection(handle.connection_id(), sftp.clone())
            .expect("existing shared connection");
        registry.mark_state_without_event(handle.connection_id(), ConnectionState::Active);
        router
            .bind_connection(&node_id, handle.connection_id().to_string())
            .unwrap();
        let expected_consumers = vec![terminal, sftp];
        assert_eq!(handle.info().ref_count, 2);
        assert_eq!(handle.info().consumers, expected_consumers);

        workspace.update(cx, |workspace, cx| {
            assert!(!workspace.settings_store.settings().ai.enabled);
            // The drawer stays collapsed on launch even though the saved settings
            // left it expanded, and the rail toggle is pointed at 活动会话.
            assert!(!workspace.context_sidebar_visible());
            assert!(!workspace.active_sessions_sidebar_visible());
            assert_eq!(
                workspace.active_context_sidebar_panel,
                ContextSidebarPanel::Sessions
            );
            assert!(workspace.toggle_context_sidebar_panel(ContextSidebarPanel::Sessions, cx));
            assert!(workspace.active_sessions_sidebar_visible());
            assert!(!workspace.toggle_ai_sidebar(cx));
            assert!(workspace.active_sessions_sidebar_visible());

            workspace.embedded_sftp_sidebar_resizing = true;
            assert!(workspace.toggle_context_sidebar_panel(ContextSidebarPanel::HostTools, cx));
            assert!(!workspace.active_sessions_sidebar_visible());
            assert!(!workspace.embedded_sftp_sidebar_resizing);

            assert!(workspace.toggle_context_sidebar_panel(ContextSidebarPanel::Sessions, cx));
            assert!(workspace.active_sessions_sidebar_visible());
            workspace.embedded_sftp_sidebar_resizing = true;
            assert!(workspace.toggle_context_sidebar_panel(ContextSidebarPanel::Sessions, cx));
            assert!(!workspace.active_sessions_sidebar_visible());
            assert!(!workspace.embedded_sftp_sidebar_resizing);
        });

        // Drawer visibility owns no physical connection or logical consumer.
        assert_eq!(handle.state(), ConnectionState::Active);
        assert_eq!(handle.info().ref_count, 2);
        assert_eq!(handle.info().consumers, expected_consumers);
        assert_eq!(
            router.node_state(&node_id).unwrap().state.readiness,
            NodeReadiness::Ready
        );
    }

    #[test]
    fn repeated_clicks_collapse_only_the_visible_context_panel() {
        assert!(should_collapse_context_sidebar_panel(
            true,
            ContextSidebarPanel::Sessions,
            ContextSidebarPanel::Sessions,
        ));
        assert!(!should_collapse_context_sidebar_panel(
            true,
            ContextSidebarPanel::Sessions,
            ContextSidebarPanel::HostTools,
        ));
        assert!(!should_collapse_context_sidebar_panel(
            false,
            ContextSidebarPanel::Sessions,
            ContextSidebarPanel::Sessions,
        ));
    }

    #[test]
    fn embedded_sftp_resize_measures_from_the_actual_split_bounds() {
        assert_eq!(embedded_sftp_session_fraction(340.0, 140.0, 400.0), 0.5);
        assert_eq!(
            embedded_sftp_session_fraction(100.0, 140.0, 400.0),
            EMBEDDED_SFTP_MIN_SESSION_FRACTION
        );
        assert_eq!(
            embedded_sftp_session_fraction(600.0, 140.0, 400.0),
            EMBEDDED_SFTP_MAX_SESSION_FRACTION
        );
    }

    #[test]
    fn context_sidebar_resize_excludes_the_fixed_right_rail() {
        // Requests stay raw so the resize owner can still see values below the
        // drawer's minimum; clamping belongs to set_ai_sidebar_width alone.
        assert_eq!(
            ai_sidebar_width_from_cursor_value(852.0, 1_200.0, 48.0),
            300.0
        );
        assert_eq!(
            ai_sidebar_width_from_cursor_value(752.0, 1_200.0, 48.0),
            400.0
        );
        assert_eq!(
            ai_sidebar_width_from_cursor_value(1_150.0, 1_200.0, 48.0),
            2.0
        );
    }

    #[test]
    fn context_sidebar_collapse_requires_dragging_below_the_absolute_floor() {
        // Holding the seam at the 280px floor is still a resize on every window
        // size, because the requested width never reaches the collapse target.
        assert!(!context_sidebar_collapse_pending(280.0));
        assert!(!context_sidebar_collapse_pending(
            AI_SIDEBAR_ABSOLUTE_MIN_WIDTH + 40.0
        ));
        // Dragging to 100px and beyond is the "put it away" gesture.
        assert!(context_sidebar_collapse_pending(CONTEXT_SIDEBAR_COLLAPSE_WIDTH));
        assert!(context_sidebar_collapse_pending(CONTEXT_SIDEBAR_COLLAPSE_WIDTH - 1.0));
        assert!(context_sidebar_collapse_pending(0.0));

        // A wide window raises the clamp floor, but the collapse target stays
        // absolute, so the requested width remains the only signal that matters.
        let wide_viewport = responsive_sidebar_width_bounds(
            2_560.0,
            AI_SIDEBAR_ABSOLUTE_MIN_WIDTH,
            AI_SIDEBAR_ABSOLUTE_MAX_WIDTH,
        );
        assert!(wide_viewport.min > AI_SIDEBAR_ABSOLUTE_MIN_WIDTH);
        assert!(!context_sidebar_collapse_pending(wide_viewport.min));
        assert!(context_sidebar_collapse_pending(CONTEXT_SIDEBAR_COLLAPSE_WIDTH));
        assert_eq!(
            clamp_responsive_sidebar_width(
                CONTEXT_SIDEBAR_COLLAPSE_WIDTH,
                2_560.0,
                AI_SIDEBAR_ABSOLUTE_MIN_WIDTH,
                AI_SIDEBAR_ABSOLUTE_MAX_WIDTH
            ),
            wide_viewport.min
        );

        // The dimmed "about to collapse" body starts at the clamp floor, not at
        // the collapse target: otherwise the stretch between them would show
        // neither width change nor feedback.
        assert!(!context_sidebar_dragged_past_minimum(
            wide_viewport.min,
            wide_viewport
        ));
        assert!(context_sidebar_dragged_past_minimum(
            wide_viewport.min - 1.0,
            wide_viewport
        ));
        let narrow_viewport = responsive_sidebar_width_bounds(
            1_200.0,
            AI_SIDEBAR_ABSOLUTE_MIN_WIDTH,
            AI_SIDEBAR_ABSOLUTE_MAX_WIDTH,
        );
        assert_eq!(narrow_viewport.min, AI_SIDEBAR_ABSOLUTE_MIN_WIDTH);
        assert!(!context_sidebar_dragged_past_minimum(280.0, narrow_viewport));
        assert!(context_sidebar_dragged_past_minimum(279.0, narrow_viewport));
    }
}
