use super::super::*;

impl Focusable for WorkspaceApp {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl WorkspaceApp {
    /// Renders modal overlays owned by the tab displayed in the current window.
    pub(in crate::workspace) fn render_tab_window_modals(
        &mut self,
        tab_id: TabId,
        tab_kind: &TabKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut modals = Vec::new();
        if *tab_kind == TabKind::Workspace {
            let page = self.tab_host.read(cx).focused_page_id(tab_id);
            if page != tab_id
                && let Some(kind) = self.tab_by_id(page, cx).map(|tab| tab.kind.clone())
            {
                return self.render_tab_window_modals(page, &kind, window, cx);
            }
        }

        let surface = self.tab_by_id(tab_id, cx).and_then(|tab| {
            tab.active_pane_id
                .and_then(|pane| {
                    self.ide_workspace
                        .read(cx)
                        .shell_surface_for_pane(pane)
                        .map(|(_, surface)| surface)
                })
                .or_else(|| {
                    (*tab_kind == TabKind::Ide)
                        .then(|| self.ide_workspace.read(cx).surface(tab_id))
                        .flatten()
                })
        });
        if let Some(modal) =
            surface.and_then(|surface| self.ide_workspace.read(cx).modal_for_surface(&surface))
        {
            modals.push(modal.into_any_element());
        }

        let window_id = window.window_handle().window_id();
        let document_dialog_owned_by_window = self
            .ai_entity
            .read(cx)
            .knowledge_document_dialog_owned_by(window_id);
        match tab_kind {
            TabKind::Settings => {
                if let Some(modal) = self.render_settings_navigation_editor(cx) {
                    modals.push(modal);
                }
                if let Some(modal) = self.render_ai_mcp_add_server_dialog(cx) {
                    modals.push(modal);
                }
                if let Some(modal) = self.render_knowledge_create_collection_dialog(cx) {
                    modals.push(modal);
                }
                if document_dialog_owned_by_window
                    && let Some(modal) = self.render_knowledge_new_document_dialog(cx)
                {
                    modals.push(modal);
                }
                if let Some(modal) = self.render_knowledge_delete_confirm_dialog(cx) {
                    modals.push(modal);
                }
                if self
                    .settings_workspace
                    .read(cx)
                    .keybinding_reset_confirm_snapshot()
                    .is_some()
                {
                    modals.push(self.render_keybinding_reset_all_confirm_dialog(cx));
                }
                if let Some(modal) = self.render_settings_managed_key_dialog(cx) {
                    modals.push(modal);
                }
                if let Some(modal) = self.render_portable_password_change_dialog(cx) {
                    modals.push(modal);
                }
                if let Some(modal) = self.render_privilege_credential_dialog(cx) {
                    modals.push(modal);
                }
                if let Some(modal) = self.render_terminal_trigger_editor_dialog(cx) {
                    modals.push(modal);
                }
            }
            TabKind::Knowledge => {
                if let Some(modal) = self.render_knowledge_create_collection_dialog(cx) {
                    modals.push(modal);
                }
                if document_dialog_owned_by_window
                    && let Some(modal) = self.render_knowledge_new_document_dialog(cx)
                {
                    modals.push(modal);
                }
                if let Some(modal) = self.render_knowledge_delete_confirm_dialog(cx) {
                    modals.push(modal);
                }
            }
            TabKind::Forwards => {
                let _scope = self.enter_forwarding_page(tab_id, cx);
                let Some(node_id) = self.forwarding.read(cx).node_for_tab(tab_id) else {
                    return modals;
                };
                let has_background = self.background_surface_active("forwards");
                // The renderers preserve the forwarding module's private state boundary
                // and return an empty element when no corresponding modal is active.
                modals.push(self.render_forward_edit_modal(
                    node_id.clone(),
                    tab_id,
                    has_background,
                    window,
                    cx,
                ));
                modals.push(self.render_forward_delete_confirm(
                    node_id,
                    tab_id,
                    has_background,
                    cx,
                ));
            }
            TabKind::Sftp => {
                let _scope = self.enter_sftp_surface(sftp::SftpSurfaceId::Tab(tab_id));
                if let Some(dialog) = self.sftp_view().read(cx).dialog() {
                    let has_background = self.terminal_background_preferences("sftp").is_some();
                    modals.push(self.render_sftp_dialog(dialog, has_background, cx));
                }
            }
            TabKind::FileManager => {
                if self.file_manager.read(cx).dialog.is_some() {
                    let has_background = self
                        .terminal_background_preferences("file_manager")
                        .is_some();
                    modals.push(self.render_file_manager_dialog(window, has_background, cx));
                }
            }
            _ => {}
        }
        let _sidebar_scope = self.enter_sftp_surface(sftp::SftpSurfaceId::Sidebar);
        if self
            .window_registry
            .handle_for_role(window_registry::WindowRole::Main)
            .is_some_and(|handle| handle.window_id() == window_id)
            && *tab_kind != TabKind::Sftp
            && self.active_sessions_sidebar_visible()
            && self.embedded_sftp_node_id.is_some()
            && self.sftp_view().read(cx).current_surface_id == Some(sftp::SftpSurfaceId::Sidebar)
            && let Some(dialog) = self.sftp_view().read(cx).dialog()
        {
            // Sidebar-owned dialogs stay at the window root so previews and
            // confirmations are never clipped by the narrow sidebar region.
            modals.push(self.render_sftp_dialog(dialog, false, cx));
        }
        modals
    }
}

impl WorkspaceApp {
    pub(in crate::workspace) fn render_main_window(
        &mut self,
        window_background: &Entity<window_shell::WorkspaceWindowBackgroundEntity>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let window_id = window.window_handle().window_id();
        let active_ime_target = self.active_ime_target_for_window(window_id, cx);
        self.workspace_input.update(cx, |input, cx| {
            input.sync_active_target(active_ime_target, cx);
        });
        self.begin_selectable_text_frame();
        self.schedule_pending_auto_close_terminal_sessions(window, cx);
        self.sync_ai_workspace_visibility(cx);
        self.sync_knowledge_cache_visibility(cx);
        self.sync_terminal_render_caches(cx);
        let cloud_sync_confirm_open = self.cloud_sync.read(cx).view.confirm.is_some();
        if self.app_lock.locked {
            window.set_window_title(&SharedString::from(
                self.i18n.t("settings_view.general.app_lock_window_title"),
            ));
            return self.render_app_lock_screen(window, cx);
        }
        // Confirmation snapshots are immutable frame inputs. Sampling each
        // owner once avoids repeatedly cloning typed payloads during render.
        let ai_chat_confirm_snapshot = self.ai_entity.read(cx).chat_confirm_snapshot();
        let overlay_confirm_snapshot = self.overlay.read(cx).confirm_snapshot();
        let tab_close_confirm_open = self.tab_host.read(cx).close_confirm().is_some();
        let title = self
            .active_tab(cx)
            .map(|tab| self.tab_display_title(tab))
            .unwrap_or_else(|| "OxideLab".to_string());
        // Keep Entity borrows out of window rendering callbacks.
        let active_tab_projection = self
            .active_tab(cx)
            .map(|tab| (tab.id, tab.kind.clone(), tab.root_pane.clone()));
        window.set_window_title(&SharedString::from(title));
        let vibrancy_mode =
            effective_vibrancy_mode(self.settings_store.settings(), &self.render_policy);
        // Modal/command-palette backdrop blur follows the active render profile
        // just like Tauri's linuxBackdropBlurClass compatibility gate.
        set_tauri_backdrop_blur_allowed(self.render_policy.allow_background_blur);
        if self.needs_active_pane_focus
            && !window.has_active_prompt()
            && active_tab_projection.as_ref().is_some_and(|(_, kind, _)| {
                !matches!(
                    kind,
                    TabKind::Settings
                        | TabKind::FileManager
                        | TabKind::Graphics
                        | TabKind::Runtime
                        | TabKind::ConnectionPool
                        | TabKind::Topology
                        | TabKind::NotificationCenter
                        | TabKind::PluginManager
                        | TabKind::Plugin { .. }
                        | TabKind::CloudSync
                        | TabKind::Knowledge
                        | TabKind::RemoteDesktop
                )
            })
            && self.focused_search_pane(cx).is_none()
            && self.connection_form_state(cx).form.is_none()
            && let Some(pane) = self.active_pane(cx)
        {
            self.needs_active_pane_focus = false;
            self.clear_ai_sidebar_keyboard_focus(cx);
            if let Some(surface) = self.active_ide_surface(cx) {
                window.on_next_frame(move |window, cx| {
                    if !window.has_active_prompt() {
                        window.focus(&surface.read(cx).focus_handle(cx), cx);
                    }
                });
            } else {
                window.on_next_frame(move |window, cx| {
                    if !window.has_active_prompt() {
                        pane.update(cx, |pane, cx| pane.focus(window, cx));
                    }
                });
            }
        }

        self.split_drop_regions.borrow_mut().clear();
        let content = if let Some((tab_id, tab_kind, root_pane)) = &active_tab_projection {
            match (tab_kind, root_pane) {
                (TabKind::Settings, _) => self.render_settings_surface(cx),
                (TabKind::FileManager, _) => self.render_file_manager_surface(window, cx),
                (TabKind::Graphics, _) => self.render_graphics_surface(window, cx),
                (TabKind::Runtime, _) => self.render_connection_runtime_surface(cx),
                (TabKind::ConnectionPool, _) => {
                    // Old workspaces may restore the retired connection-pool tab.
                    // Keep it readable by showing the runtime overview instead.
                    self.host_tools.update(cx, |host_tools, _cx| {
                        host_tools.reset_runtime_section();
                    });
                    self.render_connection_runtime_surface(cx)
                }
                (TabKind::Topology, _) => self.render_topology_surface(cx),
                (TabKind::NotificationCenter, _) => self.render_notification_center_surface(cx),
                (TabKind::Sftp, _) => self.render_sftp_surface(window, cx),
                (TabKind::Ide, _) => self.render_ide_surface(cx),
                (TabKind::Forwards, _) => self.render_forwards_surface(window, cx),
                (TabKind::PluginManager, _) => self.render_plugin_manager_surface(cx),
                (TabKind::Plugin { plugin_id, tab_id }, _) => {
                    let plugin_id = plugin_id.clone();
                    let tab_id = tab_id.clone();
                    self.render_native_plugin_tab_surface(&plugin_id, &tab_id, cx)
                }
                (TabKind::CloudSync, _) => self.render_cloud_sync_surface(cx),
                (TabKind::Knowledge, _) => self.render_knowledge_workspace_surface(
                    KnowledgeWorkspaceLayout::MainWindow,
                    window,
                    cx,
                ),
                (TabKind::RemoteDesktop, _) => {
                    self.render_remote_desktop_surface(*tab_id, window, cx)
                }
                (_, Some(root_pane)) => self.render_terminal_surface(root_pane, window, cx),
                _ => {
                    let available_width = self.welcome_main_content_width(window, cx);
                    self.render_empty_workspace(available_width, cx)
                }
            }
        } else {
            let available_width = self.welcome_main_content_width(window, cx);
            self.render_empty_workspace(available_width, cx)
        };
        let content = if let Some((tab, _, _)) = &active_tab_projection {
            self.wrap_split_drop_region(*tab, None, content, window, cx)
        } else {
            content
        };
        let content = self.wrap_content_background(
            window_background,
            content,
            active_tab_projection
                .as_ref()
                .map(|(_, kind, _)| tab_background_key(kind)),
            window,
            cx,
        );
        let active_tab_window_modals = active_tab_projection
            .as_ref()
            .map(|(tab_id, kind, _)| self.render_tab_window_modals(*tab_id, kind, window, cx))
            .unwrap_or_default();
        // The session manager is drawer-owned, so its dialogs must render at the
        // window root and stay visible even when the welcome page has no tab.
        let show_group_manager = self.session_manager.read(cx).show_group_manager;
        let show_delete_confirm = self.session_manager.read(cx).delete_confirm.is_some();
        let session_manager_group_manager = if show_group_manager {
            Some(self.render_group_manager_dialog(window, cx))
        } else {
            None
        };
        let session_manager_delete_confirm = if show_delete_confirm {
            Some(self.render_session_manager_delete_confirm(cx))
        } else {
            None
        };
        // Settings and Knowledge share one root-mounted select portal. Keeping it
        // above tab-owned modals lets both surfaces use the same anchored control.
        let settings_select_overlay = self.render_settings_select_overlay(window, cx);
        let window_background_layer =
            self.render_workspace_window_background(window_background, window, cx);
        let has_window_background = window_background_layer.is_some();
        let native_update_notification = self.render_native_update_notification(cx);
        let show_connection_cards = !self
            .connection_flow
            .read(cx)
            .has_keyboard_interactive_challenge();
        let overlay_layers = {
            let tokens = self.tokens;
            let mono_font_family = settings_mono_font_family(self.settings_store.settings());
            let control_exit_duration = oxideterm_gpui_ui::motion::duration(
                &tokens,
                oxideterm_gpui_ui::motion::MotionDuration::Control,
            );
            self.overlay.update(cx, |overlay, cx| {
                overlay.set_control_exit_duration(control_exit_duration, cx);
                overlay.render_layers(
                    &tokens,
                    mono_font_family,
                    native_update_notification,
                    cx,
                )
            })
        };
        let zen_mode = self.settings_store.settings().sidebar_ui.zen_mode;
        let titlebar_visible = self.window_titlebar_visible(window);
        let effective_titlebar_height = self.window_titlebar_height(window);
        let resize_hotzone_visible =
            !zen_mode && (!self.sidebar_collapsed || self.context_sidebar_pinned);
        let sidebar_resize_cursor_active = (resize_hotzone_visible
            && self.sidebar_resize_hotzone_hovered)
            || self.sidebar_resizing
            || self.ai_entity.read(cx).chat_ui().sidebar_resizing;
        let embedded_sftp_resize_cursor_active = self.embedded_sftp_sidebar_resizing;
        let read_only_selection_workspace = cx.entity();
        self.update_main_window_tabbar_drop_bounds(window, titlebar_visible, zen_mode, cx);

        let mut key_context = gpui::KeyContext::new_with_defaults(cx.platform_info().os);
        key_context.add("Workspace");
        #[cfg(target_os = "macos")]
        if self
            .settings_workspace
            .read(cx)
            .keybinding_recording_action_id()
            .is_some()
        {
            key_context.add("KeybindingRecording");
        }
        if self.active_window_modal_owner(cx).is_some() && !self.ide_modal_owns_input(cx) {
            // IDE dialogs register this context on their independently observed window layer.
            key_context.add(oxideterm_gpui_ui::modal::MODAL_KEY_CONTEXT);
        }

        div()
            .id("workspace-root")
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(workspace_background(
                &self.tokens,
                vibrancy_mode,
                has_window_background,
            ))
            .text_color(rgb(self.tokens.ui.text))
            .font_family(settings_ui_font_family(
                &self.settings_store.settings().appearance.ui_font_family,
            ))
            .when(sidebar_resize_cursor_active, |root| {
                root.cursor(CursorStyle::ResizeColumn)
            })
            .when(embedded_sftp_resize_cursor_active, |root| {
                root.cursor(CursorStyle::ResizeRow)
            })
            .track_focus(&self.focus_handle)
            .key_context(key_context)
            .on_hover(cx.listener(|this, hovered: &bool, _window, cx| {
                if !*hovered {
                    this.handle_workspace_mouse_leave(cx);
                }
            }))
            // Host Tools actions bubble here from both sidebar pages and portaled dialogs.
            .on_action(
                cx.listener(|this, request: &HostToolsWindowRequest, window, cx| {
                    this.handle_host_tools_window_request(request, window, cx);
                    cx.stop_propagation();
                }),
            )
            .on_action(cx.listener(|this, _: &Quit, _window, cx| {
                this.request_application_quit(cx);
                cx.stop_propagation();
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _event: &MouseDownEvent, _window, cx| {
                    // Popovers inside the command bar stop propagation. Any
                    // remaining workspace click is outside those overlays and
                    // should dismiss them without stealing the original click.
                    this.close_terminal_command_overlays(cx);
                }),
            )
            .capture_any_mouse_down(cx.listener(|this, event: &MouseDownEvent, _window, cx| {
                let Some(target) = this.active_ime_target(cx) else {
                    return;
                };
                let owns_selection = matches!(
                    target,
                    ime::WorkspaceImeTarget::ActiveSessionSearch
                        | ime::WorkspaceImeTarget::KnowledgeSearch
                );
                if owns_selection
                    && this
                        .text_input_anchors
                        .get(target.anchor_id())
                        .is_none_or(|anchor| !anchor.bounds.contains(&event.position))
                {
                    this.clear_ime_selection();
                    cx.notify();
                }
            }))
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape"
                    && this.cancel_file_manager_bookmarks_resize(
                        window.window_handle().window_id(),
                        cx,
                    )
                {
                    window.prevent_default();
                    cx.stop_propagation();
                    return;
                }
                if event.keystroke.key == "escape" && this.cancel_tab_merge_drag(cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                    return;
                }
                let page = this.active_content_tab_id(cx);
                let kind = page
                    .and_then(|id| this.tab_by_id(id, cx))
                    .map(|tab| tab.kind.clone());
                let _sftp_scope = this.enter_sftp_surface(if kind == Some(TabKind::Sftp) {
                    sftp::SftpSurfaceId::Tab(page.unwrap())
                } else {
                    sftp::SftpSurfaceId::Sidebar
                });
                let _forward_scope = (kind == Some(TabKind::Forwards))
                    .then(|| this.enter_forwarding_page(page.unwrap(), cx));
                // The top rendered blocking portal owns every key before
                // background IME, terminal, and shortcut routing can observe it.
                if this.capture_active_window_modal_key(event, window, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                    return;
                }
                if this.active_window_modal_owner(cx).is_some() {
                    // Yield only to the modal's own input or editor, never background routing.
                    return;
                }
                if this.search_editor_focused(window, cx) {
                    if this.handle_search_editor_key(event, window, cx) {
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                    return;
                }
                if this
                    .plugin_ui_state(cx)
                    .focused_text_area_context(window, cx)
                    .is_some()
                    || this.quick_command_text_editor_focused(window, cx)
                    || this
                        .tab_host
                        .read(cx)
                        .panes()
                        .values()
                        .any(|pane| pane.read(cx).paste_editor_focused(window, cx))
                {
                    // Windows emits committed characters only after an unhandled
                    // keydown. Do not let pane-level capture override the modal
                    // route that gives document keys to the focused editor.
                    return;
                }
                let active_ime_target =
                    this.active_ime_target_for_window(window.window_handle().window_id(), cx);
                let active_ime_should_receive_key = active_ime_target.is_some()
                    && this.defer_active_ime_key(&event.keystroke, window, cx);
                if active_ime_should_receive_key {
                    // Tauri DOM inputs let printable keydown bubble while the
                    // browser performs the actual text mutation through the
                    // input/composition pipeline. GPUI follows the same shape:
                    // if we stop propagation here, the platform input handler
                    // may not receive the character or IME candidate control.
                    return;
                }
                if active_ime_target.is_some()
                    && this.handle_active_text_input_edit_shortcut(&event.keystroke, cx)
                {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if active_ime_target.is_some()
                    && this.handle_active_text_input_delete_selection(&event.keystroke, cx)
                {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if active_ime_target.is_some()
                    && this.handle_active_text_input_newline(&event.keystroke, cx)
                {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if active_ime_target.is_some()
                    && this.handle_active_text_input_transpose(&event.keystroke, cx)
                {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.handle_privilege_credential_picker_key(event, window, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.handle_compact_terminal_command_composer_key(event, window, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if active_ime_target.is_some()
                    && this.handle_active_text_input_navigation(&event.keystroke, cx)
                {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.handle_host_process_search_key(event, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.handle_host_docker_search_key(event, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.handle_host_service_search_key(event, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.handle_host_log_search_key(event, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.handle_host_tmux_search_key(event, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.handle_host_port_search_key(event, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.handle_host_schedule_search_key(event, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.handle_host_filesystem_search_key(event, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.handle_host_package_search_key(event, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.handle_cloud_sync_select_key(event, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if !this.command_palette.read(cx).is_open()
                    && this
                        .settings_workspace
                        .read(cx)
                        .keybinding_recording_action_id()
                        .is_none()
                    && crate::keybindings::keystroke_matches_action(
                        &event.keystroke,
                        "app.commandPalette",
                        &this.settings_store.settings().keybindings.overrides,
                    )
                {
                    this.open_command_palette(window, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this
                    .settings_workspace
                    .read(cx)
                    .keybinding_recording_action_id()
                    .is_some()
                    && this.active_surface == ActiveSurface::Settings
                    && this.settings_workspace.read(cx).route_snapshot().active_tab
                        == SettingsTab::Keybindings
                {
                    this.handle_keybinding_recording_key(event, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                } else if {
                    let quick_commands = &this.terminal.read(cx).quick_commands;
                    quick_commands.execution_pending()
                } {
                    if event.keystroke.key.as_str() == "escape" {
                        this.cancel_quick_command_parameter_input(window, cx);
                        window.prevent_default();
                        cx.stop_propagation();
                    } else if event.keystroke.key.as_str() == "enter" {
                        this.confirm_quick_command_parameter_input(window, cx);
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                } else if {
                    let quick_commands = &this.terminal.read(cx).quick_commands;
                    quick_commands.is_open()
                        && quick_commands.focused_input().is_some()
                        && !this.quick_command_text_editor_focused(window, cx)
                } {
                    this.handle_quick_commands_key(event, window, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.handle_terminal_command_overlay_escape(event, window, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.handle_ai_inline_panel_key(event, window, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.sftp_presentation_request.is_some() {
                    if event.keystroke.key.eq_ignore_ascii_case("escape") {
                        this.sftp_presentation_request = None;
                        cx.notify();
                    }
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.handle_transient_workspace_overlay_escape(event, window, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.handle_privilege_prompt_helper_key(event, window, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.terminal_command_composer_editor_focused(window, cx) {
                    if event.keystroke.key == "enter"
                        && (event.keystroke.modifiers.control || event.keystroke.modifiers.platform)
                    {
                        let document_id =
                            this.terminal_command_composer.read(cx).active_document_id();
                        this.start_terminal_command_composer(document_id, cx);
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                    // The editor owns its complete key model, including Tab and
                    // navigation keys that otherwise fall through to the pane.
                } else if window.context_stack().iter().any(|context| {
                    context
                        .primary()
                        .is_some_and(|entry| entry.key == "TextEditor")
                }) && cx
                    .try_global::<oxideterm_gpui_editor::EditorKeybindings>()
                    .is_some_and(|bindings| bindings.resolve(&event.keystroke).is_some())
                {
                    // The editor owns its complete key model, including Tab and
                    // navigation keys that otherwise fall through to the pane.
                } else if this.handle_knowledge_workspace_key(event, window, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.knowledge_text_editor_focused(window, cx) {
                    // Notes editors and menus own their keys instead of falling through
                    // to terminal shortcuts.
                } else if this.forward_remote_desktop_key_from_capture(event, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this
                    .active_content_tab(cx)
                    .is_some_and(|tab| tab.kind == TabKind::Sftp)
                    && this.sftp_view().read(cx).dialog.is_none()
                    && this.sftp_view().read(cx).focused_input.is_none()
                    && crate::keybindings::ACTION_DEFINITIONS
                        .iter()
                        .any(|definition| {
                            definition.scope == crate::keybindings::ActionScope::Sftp
                                && crate::keybindings::keystroke_matches_action(
                                    &event.keystroke,
                                    &definition.id,
                                    &this.settings_store.settings().keybindings.overrides,
                                )
                        })
                    && this.handle_sftp_key(event, window, cx)
                {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this
                    .active_content_tab(cx)
                    .is_some_and(|tab| tab.kind == TabKind::FileManager)
                    && this.file_manager.read(cx).dialog.is_none()
                    && this.file_manager.read(cx).focused_input.is_none()
                    && crate::keybindings::matched_scoped_action(
                        &event.keystroke,
                        crate::keybindings::ActionScope::FileManager,
                        &this.settings_store.settings().keybindings.overrides,
                    )
                    .is_some()
                    && this.handle_file_manager_key(event, cx)
                {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.dispatch_registered_keybinding(event, window, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if !this.registered_keybinding_matches(event)
                    && this.dispatch_runtime_plugin_keybinding(event, cx)
                {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.forward_terminal_tab_from_capture(event, window, cx) {
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.active_session_manager_input(cx).is_some() {
                    let _ = this.handle_session_manager_key(event, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this
                    .active_content_tab(cx)
                    .is_some_and(|tab| tab.kind == TabKind::Forwards)
                    && this.forwarding.read(cx).view().focused_input.is_some()
                {
                    let _ = this.handle_forwards_key(event, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this
                    .active_content_tab(cx)
                    .is_some_and(|tab| tab.kind == TabKind::Graphics)
                    && this.graphics.read(cx).focused_input().is_some()
                {
                    let _ = this.handle_graphics_key(event, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.sftp_view().read(cx).focused_input().is_some()
                    || this
                        .active_content_tab(cx)
                        .is_some_and(|tab| tab.kind == TabKind::Sftp)
                {
                    // Embedded SFTP inputs keep their keyboard model while a terminal tab is active.
                    let _ = this.handle_sftp_key(event, window, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this
                    .active_content_tab(cx)
                    .is_some_and(|tab| tab.kind == TabKind::FileManager)
                {
                    let _ = this.handle_file_manager_key(event, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.focused_settings_input.is_some()
                    || this
                        .settings_workspace
                        .read(cx)
                        .settings_entity_focused_input()
                        .is_some()
                    || this.ai_entity.read(cx).focused_settings_input().is_some()
                {
                    let _ = this.handle_settings_input_key(event, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                } else if this.ai_sidebar_visible()
                    && this.ai_entity.read(cx).sidebar_keyboard_target_focused()
                {
                    let _ = this.handle_ai_sidebar_key(event, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                }
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                this.handle_workspace_key(event, window, cx);
            }))
            .on_key_up(cx.listener(|this, event: &KeyUpEvent, _window, cx| {
                if this.forward_remote_desktop_key_up(event, cx) {
                    cx.stop_propagation();
                }
            }))
            .on_modifiers_changed(cx.listener(
                |this, event: &ModifiersChangedEvent, _window, cx| {
                    let _ = this.forward_remote_desktop_modifiers_changed(event, cx);
                },
            ))
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.check_context_sidebar_boundary_on_mouse_move(
                    f32::from(event.position.x),
                    window,
                    cx,
                );
                this.update_sidebar_resize(event, window, cx);
                this.update_file_manager_bookmarks_resize(event, window, cx);
                this.update_knowledge_resize(event, window, cx);
                this.update_embedded_sftp_sidebar_resize(event, cx);
                this.update_ai_sidebar_resize(event, window, cx);
                this.update_sftp_pane_resize(event, window, cx);
                this.update_sftp_queue_resize(event, window, cx);
                this.update_terminal_command_composer_resize(event, window, cx);
                this.update_terminal_quick_commands_resize(event, cx);
                this.update_split_drag(event, window, cx);
                this.update_settings_slider_drag(event, cx);
                this.update_terminal_cast_seek_drag(event, cx);
                // Continue scrollbar dragging after the pointer leaves its thin hit target.
                this.update_tabbar_scrollbar_drag(event, window, cx);
                if this.read_only_selection_drag_active() && !event.dragging() {
                    // A platform capture loss can omit the matching mouse-up. The
                    // next buttonless move must release the logical text drag so
                    // it cannot keep swallowing unrelated workspace input.
                    this.finish_ime_selection_drag(cx);
                    this.stop_selectable_text_autoscroll();
                }
                this.update_ime_selection_drag(event.position, window, cx);
                if this.read_only_selection_drag_active() {
                    this.update_selectable_text_autoscroll(event.position, cx);
                    cx.stop_propagation();
                }
                this.update_sftp_drag_capture(event.position, cx);
                this.update_tab_drag(event, window, cx);
                if let Some(drag) = this.detached_tab_return_drag {
                    this.update_detached_tab_return_drag(drag.tab_id, event, window, cx);
                }
                if this.browser_pointer_capture_owner(cx).is_some() {
                    cx.stop_propagation();
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _event: &MouseDownEvent, window, cx| {
                    this.release_active_remote_desktop_inputs(cx);
                    this.dismiss_transient_workspace_overlays_from_outside_pointer(window, cx);
                    this.blur_text_inputs(cx);
                    this.clear_read_only_ime_selection(cx);
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, _event: &MouseDownEvent, window, cx| {
                    this.release_active_remote_desktop_inputs(cx);
                    // Browser context menus and Radix popovers both treat
                    // outside pointer activity as a transient-layer dismiss.
                    // Right-click keeps input focus alone but must not leave an
                    // old menu/select open behind the next context action.
                    let _ =
                        this.dismiss_transient_workspace_overlays_from_outside_pointer(window, cx);
                }),
            )
            .on_scroll(cx.listener(|this, _event: &ScrollEvent, _window, cx| {
                // Portal backdrops already occlude wheel input. This catches
                // inline select/popover states that have no full-window layer,
                // closing them before the same wheel event scrolls the page or
                // terminal underneath.
                if this.dismiss_transient_workspace_overlays(cx) {
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_mouse_up_all(move |event, phase, _hitbox, _window, cx| {
                if phase == gpui::DispatchPhase::Capture && event.button == MouseButton::Left {
                    read_only_selection_workspace.update(cx, |this, cx| {
                        if this.read_only_selection_drag_active() {
                            // This listener deliberately ignores hit testing: a
                            // release outside the window or behind an occluding
                            // surface still owns the active text selection drag.
                            this.finish_ime_selection_drag(cx);
                            this.stop_selectable_text_autoscroll();
                        }
                    });
                }
                if phase == gpui::DispatchPhase::Bubble && event.button == MouseButton::Left {
                    // File lists finish valid drops first. A release outside their hitboxes
                    // must still retire the SFTP drag, including releases outside the root.
                    read_only_selection_workspace.update(cx, |this, cx| {
                        if this.cancel_sftp_drag_capture(cx) {
                            cx.notify();
                        }
                    });
                }
            })
            .capture_any_mouse_up(cx.listener(|this, event: &MouseUpEvent, window, cx| {
                if event.button == MouseButton::Left
                    && this.browser_pointer_capture_owner(cx).is_some_and(|owner| {
                        // SFTP drop targets consume mouse-up during bubbling, after capture.
                        owner != browser_behavior::BrowserPointerCaptureOwner::SftpFileDrag
                    })
                {
                    this.finish_workspace_pointer_captures(event, window, cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, event: &MouseUpEvent, window, cx| {
                    this.finish_workspace_pointer_captures(event, window, cx);
                }),
            )
            .on_action(cx.listener(|this, _: &NewTerminal, window, cx| {
                let _ = this.create_local_terminal_tab(window, cx);
            }))
            .on_action(cx.listener(
                |this, action: &oxideterm_gpui_editor::ManageLanguagePlugin, window, cx| {
                    this.open_language_plugin(&action.plugin_id, window, cx);
                },
            ))
            .on_action(cx.listener(|this, _: &ShellLauncher, _window, cx| {
                this.open_local_shell_launcher(cx);
            }))
            .on_action(cx.listener(|this, _: &CloseTab, window, cx| {
                this.request_close_active_tab(window, cx);
            }))
            .on_action(cx.listener(|this, _: &CloseOtherTabs, window, cx| {
                this.request_close_other_tabs_or_active_pane(window, cx);
            }))
            .on_action(cx.listener(|this, _: &NewConnection, window, cx| {
                this.open_new_connection_form(window, cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleSidebar, _window, cx| {
                let _ = this.toggle_context_sidebar_panel(ContextSidebarPanel::Sessions, cx);
            }))
            .on_action(cx.listener(|this, _: &CommandPalette, window, cx| {
                this.open_command_palette(window, cx);
            }))
            .on_action(cx.listener(|this, _: &ZenMode, _window, cx| {
                this.toggle_zen_mode(cx);
            }))
            .on_action(cx.listener(|_this, _: &ToggleFullscreen, window, cx| {
                // Full-screen transitions stay owned by the native window and
                // must not fall through as terminal input.
                window.toggle_fullscreen();
                cx.stop_propagation();
            }))
            .on_action(cx.listener(|this, _: &NextTab, window, cx| {
                this.next_tab(true, window, cx);
                // GPUI dispatches the action before the raw key event. Stop here so the
                // workspace keybinding capture does not advance the tab a second time.
                cx.stop_propagation();
            }))
            .on_action(cx.listener(|this, _: &PrevTab, window, cx| {
                this.next_tab(false, window, cx);
                // Keep previous-tab navigation on the same single-dispatch path.
                cx.stop_propagation();
            }))
            .on_action(cx.listener(|this, _: &SplitHorizontal, window, cx| {
                this.split_active_pane(SplitDirection::Horizontal, window, cx);
            }))
            .on_action(cx.listener(|this, _: &SplitVertical, window, cx| {
                this.split_active_pane(SplitDirection::Vertical, window, cx);
            }))
            .on_action(cx.listener(|this, _: &ClosePane, window, cx| {
                this.close_active_pane(window, cx);
            }))
            .on_action(cx.listener(|this, _: &SplitNavLeft, window, cx| {
                this.focus_adjacent_pane(false, window, cx);
            }))
            .on_action(cx.listener(|this, _: &SplitNavRight, window, cx| {
                this.focus_adjacent_pane(true, window, cx);
            }))
            .on_action(cx.listener(|this, _: &Copy, window, cx| {
                if this.handle_ide_modal_edit_action("c", window, cx) {
                    return;
                }
                if this.copy_active_text_input(cx) {
                    return;
                }
                if this.copy_active_ide_selection(cx) {
                    return;
                }
                if this.connection_form_state(cx).form.is_none() {
                    this.copy(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Cut, window, cx| {
                if this.handle_ide_modal_edit_action("x", window, cx) {
                    return;
                }
                if this.cut_active_text_input(cx) {
                    return;
                }
                if this.cut_active_ide_selection(cx) {
                    return;
                }
                if this.connection_form_state(cx).form.is_none() {
                    let _ = this.cut(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Paste, window, cx| {
                if this.handle_ide_modal_edit_action("v", window, cx) {
                    return;
                }
                if this.paste_active_text_input(cx) {
                    return;
                }
                if this.paste_into_active_ide_editor(cx) {
                    return;
                }
                if this.connection_form_state(cx).form.is_some() {
                    this.paste_into_new_connection_field(cx);
                } else {
                    this.paste(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &TerminalSelectAll, _window, cx| {
                this.select_all(cx);
            }))
            .on_action(cx.listener(|this, _: &Find, window, cx| {
                if this.open_active_ide_search(cx) {
                    return;
                }
                this.open_search(window, cx);
            }))
            .on_action(cx.listener(|this, _: &FindNext, _window, cx| {
                if this.select_next_active_ide_search_match(cx) {
                    return;
                }
                this.search_next(true, cx);
            }))
            .on_action(cx.listener(|this, _: &FindPrev, _window, cx| {
                if this.select_previous_active_ide_search_match(cx) {
                    return;
                }
                this.search_next(false, cx);
            }))
            .on_action(cx.listener(|this, _: &CloseSearch, window, cx| {
                this.close_search(window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenSettings, window, cx| {
                this.open_settings(window, cx);
            }))
            .on_action(cx.listener(|this, _: &FontIncrease, _window, cx| {
                this.adjust_terminal_font_size(1, cx);
            }))
            .on_action(cx.listener(|this, _: &FontDecrease, _window, cx| {
                this.adjust_terminal_font_size(-1, cx);
            }))
            .on_action(cx.listener(|this, _: &FontReset, _window, cx| {
                this.reset_terminal_font_size(cx);
            }))
            .on_action(cx.listener(|this, _: &ShowShortcuts, _window, cx| {
                this.open_shortcuts_modal(cx);
            }))
            .on_action(cx.listener(|this, _: &TerminalAiPanel, _window, cx| {
                this.toggle_terminal_ai_inline_panel(_window, cx);
            }))
            .on_action(cx.listener(|this, _: &TerminalClearScreen, _window, cx| {
                this.clear_active_terminal_screen(cx);
            }))
            .on_action(cx.listener(|this, _: &TerminalRecording, _window, cx| {
                this.toggle_active_terminal_recording(cx);
            }))
            .on_action(cx.listener(|this, _: &TerminalFreeTypeMode, _window, cx| {
                this.toggle_free_type_mode(cx);
            }))
            .on_action(cx.listener(|this, _: &PaletteEventLog, window, cx| {
                this.open_notification_center_tab(window, cx);
            }))
            .on_action(cx.listener(|this, _: &PaletteAiSidebar, _window, cx| {
                let _ = this.toggle_ai_sidebar(cx);
            }))
            .on_action(cx.listener(|this, _: &PaletteBroadcast, _window, cx| {
                this.toggle_terminal_broadcast(cx);
            }))
            .on_action(cx.listener(|this, _: &PaletteDisconnectAll, window, cx| {
                this.disconnect_all_ssh_nodes_from_palette(window, cx);
            }))
            .on_action(cx.listener(|this, _: &PaletteReconnectAll, _window, cx| {
                this.reconnect_all_link_down_nodes_from_palette(cx);
            }))
            .on_action(
                cx.listener(|this, _: &PaletteCancelReconnect, _window, cx| {
                    this.cancel_all_reconnects_from_palette(cx);
                }),
            )
            .on_action(cx.listener(|this, _: &PaletteHealthCheck, _window, cx| {
                this.run_connection_health_check_from_palette(cx);
            }))
            .on_action(cx.listener(|this, _: &PaletteResetPanes, window, cx| {
                this.reset_active_tab_to_single_pane(window, cx);
            }))
            .on_action(cx.listener(|this, _: &PaletteDetachTerminal, window, cx| {
                this.detach_active_local_terminal_from_palette(window, cx);
            }))
            .on_action(cx.listener(|this, _: &PaletteCleanupDead, _window, cx| {
                this.cleanup_dead_local_terminal_sessions_from_palette(cx);
            }))
            .on_action(cx.listener(|this, _: &SwitchLocaleEnglish, _window, cx| {
                this.switch_locale(Locale::En, cx);
            }))
            .on_action(cx.listener(|this, _: &SwitchLocaleChinese, _window, cx| {
                this.switch_locale(Locale::ZhCn, cx);
            }))
            .on_action(
                cx.listener(|this, _: &SwitchLocaleTraditionalChinese, _window, cx| {
                    this.switch_locale(Locale::ZhTw, cx);
                }),
            )
            .on_action(cx.listener(|this, _: &SwitchLocaleGerman, _window, cx| {
                this.switch_locale(Locale::De, cx);
            }))
            .on_action(cx.listener(|this, _: &SwitchLocaleSpanish, _window, cx| {
                this.switch_locale(Locale::EsEs, cx);
            }))
            .on_action(cx.listener(|this, _: &SwitchLocaleFrench, _window, cx| {
                this.switch_locale(Locale::FrFr, cx);
            }))
            .on_action(cx.listener(|this, _: &SwitchLocaleItalian, _window, cx| {
                this.switch_locale(Locale::It, cx);
            }))
            .on_action(cx.listener(|this, _: &SwitchLocaleJapanese, _window, cx| {
                this.switch_locale(Locale::Ja, cx);
            }))
            .on_action(cx.listener(|this, _: &SwitchLocaleKorean, _window, cx| {
                this.switch_locale(Locale::Ko, cx);
            }))
            .on_action(
                cx.listener(|this, _: &SwitchLocalePortugueseBrazil, _window, cx| {
                    this.switch_locale(Locale::PtBr, cx);
                }),
            )
            .on_action(
                cx.listener(|this, _: &SwitchLocaleVietnamese, _window, cx| {
                    this.switch_locale(Locale::Vi, cx);
                }),
            )
            .on_action(cx.listener(|this, _: &GoToTab1, window, cx| {
                this.go_to_tab(0, window, cx);
            }))
            .on_action(cx.listener(|this, _: &GoToTab2, window, cx| {
                this.go_to_tab(1, window, cx);
            }))
            .on_action(cx.listener(|this, _: &GoToTab3, window, cx| {
                this.go_to_tab(2, window, cx);
            }))
            .on_action(cx.listener(|this, _: &GoToTab4, window, cx| {
                this.go_to_tab(3, window, cx);
            }))
            .on_action(cx.listener(|this, _: &GoToTab5, window, cx| {
                this.go_to_tab(4, window, cx);
            }))
            .on_action(cx.listener(|this, _: &GoToTab6, window, cx| {
                this.go_to_tab(5, window, cx);
            }))
            .on_action(cx.listener(|this, _: &GoToTab7, window, cx| {
                this.go_to_tab(6, window, cx);
            }))
            .on_action(cx.listener(|this, _: &GoToTab8, window, cx| {
                this.go_to_tab(7, window, cx);
            }))
            .on_action(cx.listener(|this, _: &GoToTab9, window, cx| {
                this.go_to_tab(8, window, cx);
            }))
            .when_some(window_background_layer, |root, background| {
                // Window scope paints exactly one absolute image behind all persistent chrome.
                root.child(background)
            })
            .when(titlebar_visible, |root| {
                root.child(self.render_title_bar(show_connection_cards, window, cx))
            })
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_row()
                    .overflow_hidden()
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .min_w(px(self.tokens.metrics.min_main_width))
                            .overflow_hidden()
                            .when(!zen_mode, |main| {
                                main.child(self.render_tab_bar(window, cx))
                            })
                            .when(!titlebar_visible, |main| {
                                main.when_some(
                                    self.render_connection_status_bar(show_connection_cards, cx),
                                    |main, bar| main.child(bar),
                                )
                            })
                            .child(
                                div().flex_1().relative().overflow_hidden().child(
                                    div()
                                        .absolute()
                                        .top_0()
                                        .left_0()
                                        .right_0()
                                        .bottom_0()
                                        .child(content),
                                ),
                            ),
                    )
                    .when(!zen_mode && self.context_sidebar_rendered, |layout| {
                        // Keep the right sidebar as one root child. Splitting
                        // the gutter and content here makes resize hit-testing
                        // easy to regress on scroll-heavy Host Tools pages.
                        layout.child(self.render_animated_context_sidebar_frame(window, cx))
                    })
                    .when(!zen_mode, |layout| {
                        layout.child(self.render_context_activity_bar(window, cx))
                    }),
            )
            .when(!zen_mode && self.context_sidebar_pinned, |root| {
                root.child(
                    self.render_context_right_sidebar_resize_hotzone(effective_titlebar_height, cx),
                )
            })
            .when(sidebar_resize_cursor_active, |root| {
                root.child(
                    canvas(
                        |_, _, _| (),
                        |_, _, window, _| {
                            // A window-level override keeps the resize cursor active above
                            // blocking terminal and virtual-list hitboxes.
                            window.set_window_cursor_style(CursorStyle::ResizeColumn);
                        },
                    )
                    .absolute(),
                )
            })
            .when(embedded_sftp_resize_cursor_active, |root| {
                root.child(
                    canvas(
                        |_, _, _| (),
                        |_, _, window, _| {
                            // Keep the row-resize cursor stable while the
                            // pointer crosses either virtualized sidebar list.
                            window.set_window_cursor_style(CursorStyle::ResizeRow);
                        },
                    )
                    .absolute(),
                )
            })
            .when(
                self.file_manager_bookmarks_resize_active(window.window_handle().window_id(), cx)
                    || self
                        .browser_pointer_capture_owner(cx)
                        .is_some_and(browser_behavior::pointer_capture_needs_workspace_overlay),
                |root| root.child(self.render_workspace_pointer_capture_overlay(cx)),
            )
            .when_some(self.render_session_sort_menu(cx), |root, menu| {
                root.child(menu)
            })
            .when_some(self.render_tab_cleanup_menu(window, cx), |root, menu| {
                root.child(menu)
            })
            .when_some(
                self.render_connection_status_popover(
                    titlebar_visible,
                    show_connection_cards,
                    window,
                    cx,
                ),
                |root, popover| root.child(popover),
            )
            .when_some(self.render_context_tools_menu(window, cx), |root, menu| {
                root.child(menu)
            })
            .when(
                self.connection_form_state(cx).form.is_some() && self.ssh_tunnels.form.is_none(),
                |root| root.child(self.render_new_connection_modal(window, cx)),
            )
            .when_some(self.render_ssh_tunnel_form(window, cx), |root, dialog| {
                root.child(dialog)
            })
            .when_some(
                self.render_plugin_connection_form(window, cx),
                |root, form| root.child(form),
            )
            .when_some(self.render_ssh_algorithm_context_menu(cx), |root, menu| {
                root.child(menu)
            })
            .when_some(self.render_sftp_presentation_dialog(cx), |root, dialog| {
                root.child(dialog)
            })
            .when(self.local_shell_launcher_open, |root| {
                root.child(self.render_local_shell_launcher(window, cx))
            })
            .when(
                self.connection_form_state(cx)
                    .form
                    .as_ref()
                    .is_some_and(|form| form.jump_server_form.is_some()),
                |root| root.child(self.render_add_jump_server_modal(window, cx)),
            )
            .when_some(
                self.render_new_connection_select_overlay(window, cx),
                |root, overlay| root.child(overlay),
            )
            .when(
                self.connection_flow.read(cx).has_host_key_challenge(),
                |root| root.child(self.render_host_key_dialog(cx)),
            )
            .when(
                self.connection_flow
                    .read(cx)
                    .has_keyboard_interactive_challenge(),
                |root| root.child(self.render_keyboard_interactive_dialog(cx)),
            )
            .when(
                self.ai_entity.read(cx).settings_confirm_is_enable(),
                |root| root.child(self.render_ai_enable_confirm_dialog(cx)),
            )
            .when(
                self.ai_entity
                    .read(cx)
                    .settings_confirm_is_provider_key_remove(),
                |root| root.child(self.render_ai_provider_key_remove_confirm_dialog(cx)),
            )
            .when(
                self.ai_entity
                    .read(cx)
                    .settings_confirm_provider_name()
                    .is_some(),
                |root| root.child(self.render_ai_provider_remove_confirm_dialog(cx)),
            )
            .when(
                self.ai_entity.read(cx).chat_ui().safety_confirm_open,
                |root| root.child(self.render_ai_safety_confirm_dialog(cx)),
            )
            .when(
                self.ai_entity.read(cx).chat_ui().summarize_confirm_open,
                |root| root.child(self.render_ai_summarize_confirm_dialog(cx)),
            )
            .when(
                ai_chat_confirm_snapshot.as_ref().is_some_and(|snapshot| {
                    matches!(&snapshot.kind, ai_state::AiChatConfirmKind::ClearAll)
                }),
                |root| root.child(self.render_ai_clear_all_confirm_dialog(cx)),
            )
            .when(
                ai_chat_confirm_snapshot.as_ref().is_some_and(|snapshot| {
                    matches!(
                        &snapshot.kind,
                        ai_state::AiChatConfirmKind::DeleteMessage { .. }
                    )
                }),
                |root| root.child(self.render_ai_delete_message_confirm_dialog(cx)),
            )
            .when(
                overlay_confirm_snapshot.as_ref().is_some_and(|snapshot| {
                    matches!(
                        &snapshot.kind,
                        WorkspaceOverlayConfirmKind::SettingsReset
                            | WorkspaceOverlayConfirmKind::CommandHistoryClear { .. }
                    )
                }),
                |root| root.child(self.render_settings_reset_confirm_dialog(cx)),
            )
            .when_some(
                self.render_settings_data_directory_confirm_dialog(cx),
                |root, dialog| root.child(dialog),
            )
            .when_some(
                self.render_remote_shell_integration_confirm(cx),
                |root, dialog| root.child(dialog),
            )
            .when_some(
                self.render_terminal_trigger_quick_command_confirm(cx),
                |root, dialog| root.child(dialog),
            )
            .when(cloud_sync_confirm_open, |root| {
                root.child(self.render_cloud_sync_confirm_dialog(cx))
            })
            .when(
                matches!(
                    overlay_confirm_snapshot
                        .as_ref()
                        .map(|snapshot| &snapshot.kind),
                    Some(WorkspaceOverlayConfirmKind::NodeDisconnect { .. })
                ),
                |root| root.child(self.render_node_disconnect_confirm_dialog(cx)),
            )
            .when_some(
                self.render_host_process_confirm_dialog(cx),
                |root, dialog| root.child(dialog),
            )
            .when_some(
                self.render_host_package_confirm_dialog(cx),
                |root, dialog| root.child(dialog),
            )
            .when_some(
                self.render_host_docker_confirm_dialog(cx),
                |root, dialog| root.child(dialog),
            )
            .when_some(self.render_host_docker_logs_dialog(cx), |root, dialog| {
                root.child(dialog)
            })
            .when_some(
                self.render_host_service_confirm_dialog(cx),
                |root, dialog| root.child(dialog),
            )
            .when_some(self.render_host_service_logs_dialog(cx), |root, dialog| {
                root.child(dialog)
            })
            .when_some(self.render_host_tmux_confirm_dialog(cx), |root, dialog| {
                root.child(dialog)
            })
            .when_some(self.render_host_tmux_input_dialog(cx), |root, dialog| {
                root.child(dialog)
            })
            .when_some(
                self.render_host_schedule_confirm_dialog(cx),
                |root, dialog| root.child(dialog),
            )
            .when_some(self.render_host_schedule_logs_dialog(cx), |root, dialog| {
                root.child(dialog)
            })
            .when_some(
                self.render_native_plugin_confirm_dialog(cx),
                |root, dialog| root.child(dialog),
            )
            // Tab renaming is a main-window portal and never remounts the terminal tab.
            .when_some(self.render_tab_rename_dialog(cx), |root, dialog| {
                root.child(dialog)
            })
            .when_some(self.render_archive_command(window, cx), |root, dialog| {
                root.child(dialog)
            })
            // Tab-owned dialogs are portaled here so their backdrops cover all window chrome.
            .children(active_tab_window_modals)
            .when_some(settings_select_overlay, |root, overlay| root.child(overlay))
            .when_some(
                self.render_native_plugin_select_overlay(window, cx),
                |root, overlay| root.child(overlay),
            )
            .when_some(
                self.render_ai_sidebar_floating_overlay(window, cx),
                |root, overlay| root.child(overlay),
            )
            .when(self.terminal.read(cx).broadcast_menu_open(), |root| {
                let placement = if self.settings_store.settings().terminal.command_bar.enabled {
                    actions::TerminalBroadcastMenuPlacement::Bottom(62.0)
                } else {
                    actions::TerminalBroadcastMenuPlacement::Top(
                        effective_titlebar_height + self.tokens.metrics.tabbar_height + 6.0,
                    )
                };
                root.child(self.workspace_context_menu_backdrop(
                    self.render_terminal_broadcast_menu(placement, cx),
                    cx,
                ))
            })
            .when(self.terminal_target_popover_open, |root| {
                root.child(self.workspace_context_menu_backdrop(
                    self.render_terminal_target_popover(cx),
                    cx,
                ))
            })
            .when(self.terminal.read(cx).quick_commands.category_menu_open(), |root| {
                root.child(self.workspace_context_menu_backdrop(
                    self.render_quick_commands_category_menu(cx),
                    cx,
                ))
            })
            .when_some(
                self.terminal.read(cx).quick_commands.button_context_menu(),
                |root, menu| {
                    root.child(self.workspace_context_menu_backdrop(
                        self.render_quick_commands_button_context_menu(&menu, window, cx),
                        cx,
                    ))
                },
            )
            .when_some(
                self.render_detached_tab_return_handoff(window, cx),
                |root, handoff| root.child(handoff),
            )
            .when_some(
                self.render_tab_detach_drag_preview(window, cx),
                |root, preview| root.child(preview),
            )
            .when_some(self.render_split_drop_preview(window), |root, preview| {
                root.child(preview)
            })
            .when_some(self.render_tab_context_menu(window, cx), |root, menu| {
                root.child(menu)
            })
            .when_some(self.render_terminal_cast_player(cx), |root, player| {
                root.child(player)
            })
            .when_some(self.render_theme_editor_modal(cx), |root, modal| {
                // Theme editing is a workspace modal, not a settings-pane overlay.
                // Mount it here so the backdrop covers every persistent chrome region.
                root.child(modal)
            })
            .when_some(
                self.render_settings_ssh_config_import_dialog(cx),
                |root, modal| {
                    // Both Settings and Connections launch the same workspace
                    // import flow, so its modal cannot be owned by either page.
                    root.child(modal)
                },
            )
            .when(self.terminal_command_specs_editor_open, |root| {
                // Structured command specs use the same workspace-wide modal
                // ownership so the settings list never contains a nested editor.
                root.child(self.render_terminal_command_specs_editor_modal(cx))
            })
            .when(
                self.terminal.read(cx).quick_commands.manager_open(),
                |root| {
                    // Quick command editing is independent from the compact
                    // command-bar launcher and must cover all workspace chrome.
                    root.child(self.render_quick_commands_manager_modal(cx))
                },
            )
            .when_some(
                self.terminal
                    .read(cx)
                    .quick_commands
                    .pending_execution
                    .clone(),
                |root, execution| {
                    root.child(self.render_quick_command_parameter_modal(&execution, cx))
                },
            )
            .when(self.ai_text_editor_dialog.is_some(), |root| {
                // Long AI documents use workspace-wide modal ownership so the
                // settings list keeps compact, independently measured cards.
                root.child(self.render_ai_text_editor_modal(cx))
            })
            .when(
                self.session_manager.read(cx).oxide_import_dialog.is_some(),
                |root| {
                    // .oxide dialogs are application-level import flows. Portal
                    // them beside the command palette so their backdrop covers
                    // activity, session, tab, content, and companion sidebars.
                    root.child(self.render_oxide_import_dialog(cx))
                },
            )
            .when(
                self.session_manager.read(cx).oxide_export_dialog.is_some(),
                |root| {
                    // Export uses the same workspace-wide modal ownership as import.
                    root.child(self.render_oxide_export_dialog(cx))
                },
            )
            .when_some(session_manager_group_manager, |root, dialog| root.child(dialog))
            .when_some(session_manager_delete_confirm, |root, dialog| root.child(dialog))
            .when(self.command_palette.read(cx).is_open(), |root| {
                root.child(self.render_command_palette(window, cx))
            })
            .when(self.version_migration.open, |root| {
                root.child(self.render_version_migration_modal(window, cx))
            })
            .when(
                self.onboarding.open && !self.version_migration.open,
                |root| root.child(self.render_onboarding_modal(window, cx)),
            )
            .when(
                overlay_confirm_snapshot.as_ref().is_some_and(|snapshot| {
                    matches!(
                        &snapshot.kind,
                        WorkspaceOverlayConfirmKind::LegalNotice
                            | WorkspaceOverlayConfirmKind::ThirdPartyNotices
                    )
                }),
                |root| root.child(self.render_help_legal_notice_dialog(cx)),
            )
            .when(
                overlay_confirm_snapshot.as_ref().is_some_and(|snapshot| {
                    matches!(
                        &snapshot.kind,
                        WorkspaceOverlayConfirmKind::NativeUpdateReleaseNotes
                    )
                }),
                |root| root.child(self.render_native_update_release_notes_dialog(cx)),
            )
            .when(self.shortcuts_modal.open, |root| {
                root.child(self.render_shortcuts_modal(cx))
            })
            .when_some(self.render_app_lock_dialog(cx), |root, dialog| {
                root.child(dialog)
            })
            .when(self.mermaid_zoom.is_some(), |root| {
                root.child(self.render_mermaid_zoom_modal(window, cx))
            })
            // Keep quit and tab-close confirmations above onboarding and other
            // workspace-wide overlays so users can always confirm or cancel exit.
            .when(tab_close_confirm_open, |root| {
                root.child(self.render_tab_close_confirm_dialog(cx))
            })
            .children(overlay_layers)
            .child(WorkspaceImeElement::new(
                cx.entity(),
                self.focus_handle.clone(),
                window.window_handle().window_id(),
            ))
            .into_any_element()
    }
}

impl WorkspaceApp {
    pub(in crate::workspace) fn render_workspace_pointer_capture_overlay(
        &self,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if self.main_window_tabs.drag.is_some() {
            return self.render_tab_drag_capture(None, cx);
        }
        let cursor = match self.browser_pointer_capture_owner(cx) {
            Some(browser_behavior::BrowserPointerCaptureOwner::TabDrag) => CursorStyle::ClosedHand,
            Some(
                browser_behavior::BrowserPointerCaptureOwner::EmbeddedSftpSidebarResize
                | browser_behavior::BrowserPointerCaptureOwner::SftpQueueResize
                | browser_behavior::BrowserPointerCaptureOwner::TerminalCommandComposerResize
                | browser_behavior::BrowserPointerCaptureOwner::TerminalQuickCommandsResize,
            ) => CursorStyle::ResizeRow,
            _ => CursorStyle::ResizeColumn,
        };
        div()
            .id("workspace-pointer-capture-overlay")
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .bottom_0()
            .cursor(cursor)
            // Scroll-heavy surfaces can stop bubbling after data arrives, so
            // captured resizes and scrollbar drags move through this top layer.
            .occlude()
            .bg(rgba(0x00000000))
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.update_tab_drag(event, window, cx);
                this.update_sidebar_resize(event, window, cx);
                this.update_file_manager_bookmarks_resize(event, window, cx);
                this.update_embedded_sftp_sidebar_resize(event, cx);
                this.update_knowledge_resize(event, window, cx);
                this.update_ai_sidebar_resize(event, window, cx);
                this.update_sftp_pane_resize(event, window, cx);
                this.update_sftp_queue_resize(event, window, cx);
                this.update_terminal_command_composer_resize(event, window, cx);
                this.update_terminal_quick_commands_resize(event, cx);
                cx.stop_propagation();
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, event: &MouseUpEvent, window, cx| {
                    this.finish_workspace_pointer_captures(event, window, cx);
                    cx.stop_propagation();
                }),
            )
            .into_any_element()
    }

    pub(in crate::workspace) fn finish_workspace_pointer_captures(
        &mut self,
        event: &MouseUpEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let capture_owner = self.browser_pointer_capture_owner(cx);
        let resized_bookmarks =
            self.finish_file_manager_bookmarks_resize(window.window_handle().window_id(), cx);
        let was_read_only_dragging = self.read_only_selection_drag_active();
        self.finish_sidebar_resize(cx);
        self.finish_knowledge_resize(cx);
        self.finish_embedded_sftp_sidebar_resize(cx);
        self.finish_ai_sidebar_resize(cx);
        self.finish_sftp_pane_resize(cx);
        self.finish_sftp_queue_resize(cx);
        self.finish_terminal_command_composer_resize(cx);
        self.finish_terminal_quick_commands_resize(cx);
        self.finish_split_drag(cx);
        self.finish_settings_slider_drag(cx);
        self.finish_terminal_cast_seek_drag(cx);
        self.finish_tabbar_scrollbar_drag(cx);
        self.finish_ime_selection_drag(cx);
        self.stop_selectable_text_autoscroll();
        if let Some(drag) = self.detached_tab_return_drag {
            self.finish_detached_tab_return_drag(drag.tab_id, event, window, cx);
        }
        self.finish_tab_drag(event, window, cx);
        let cancelled_sftp_drag = self.cancel_sftp_drag_capture(cx);
        if cancelled_sftp_drag {
            cx.notify();
        }
        if capture_owner.is_some()
            || was_read_only_dragging
            || cancelled_sftp_drag
            || resized_bookmarks
        {
            cx.stop_propagation();
        }
    }

    pub(in crate::workspace) fn render_mermaid_zoom_modal(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(state) = self
            .mermaid_zoom
            .as_ref()
            .filter(|state| state.window_id == window.window_handle().window_id())
        else {
            return div().into_any_element();
        };
        let viewport = window.viewport_size();
        let max_width = f32::from(viewport.width) * 0.92;
        let max_height = f32::from(viewport.height) * 0.86;
        let title = self.i18n.t("markdown.mermaid_expand");
        let subtitle = state
            .source
            .lines()
            .find(|line| !line.trim().is_empty())
            .map(|line| line.trim().to_string())
            .unwrap_or_else(|| "Mermaid".to_string());

        deferred(
            oxideterm_gpui_ui::modal::dismissible_dialog_backdrop()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _event, _window, cx| {
                        this.mermaid_zoom = None;
                        cx.stop_propagation();
                        cx.notify();
                    }),
                )
                .child(
                    oxideterm_gpui_ui::modal_container(&self.tokens)
                        .w(px(max_width.min(state.width + 48.0).max(360.0)))
                        .max_h(px(max_height))
                        .flex()
                        .flex_col()
                        .on_mouse_down(MouseButton::Left, |_event, _window, cx| {
                            cx.stop_propagation();
                        })
                        .child(oxideterm_gpui_ui::modal_header(
                            &self.tokens,
                            title,
                            subtitle,
                        ))
                        .when_some(state.render_error.as_ref(), |modal, error| {
                            modal.child(
                                div()
                                    .px_3()
                                    .text_size(px(self.tokens.metrics.ui_text_sm))
                                    .text_color(rgb(self.tokens.ui.error))
                                    .child(format!(
                                        "{}: {error}",
                                        self.i18n.t("markdown.mermaid_unsupported")
                                    )),
                            )
                        })
                        .child(
                            oxideterm_gpui_ui::modal_body(&self.tokens)
                                .id("mermaid-zoom-modal-body-scroll")
                                .flex_1()
                                .min_h(px(0.0))
                                .selectable_overflow_y_scroll(&self.selectable_text_scroll_handle(
                                    "mermaid-zoom-modal-body-scroll",
                                ))
                                .child(
                                    div().w_full().overflow_x_scrollbar().child(
                                        div()
                                            .w(px(state.width.max(1.0)))
                                            .h(px(state.height.max(1.0)))
                                            .child(
                                                gpui::img(state.image.clone())
                                                    .w(px(state.width.max(1.0)))
                                                    .h(px(state.height.max(1.0))),
                                            ),
                                    ),
                                ),
                        ),
                ),
        )
        .with_priority(oxideterm_gpui_ui::modal::TAURI_POPOVER_LAYER_PRIORITY)
        .into_any_element()
    }
}

impl WorkspaceApp {
    pub(in crate::workspace) fn queue_workspace_tooltip(
        &mut self,
        id: impl Into<String>,
        label: impl Into<String>,
        x: f32,
        y: f32,
        cx: &mut Context<Self>,
    ) {
        self.apply_workspace_overlay_intent(
            WorkspaceOverlayIntent::QueueTooltip {
                id: id.into(),
                label: label.into(),
                x,
                y,
                force_delay: false,
            },
            cx,
        );
    }

    /// Queues a tooltip that always waits the full delay instead of inheriting
    /// the warm-switch fast path from a tooltip that was just visible.
    pub(in crate::workspace) fn queue_workspace_tooltip_delayed(
        &mut self,
        id: impl Into<String>,
        label: impl Into<String>,
        x: f32,
        y: f32,
        cx: &mut Context<Self>,
    ) {
        self.apply_workspace_overlay_intent(
            WorkspaceOverlayIntent::QueueTooltip {
                id: id.into(),
                label: label.into(),
                x,
                y,
                force_delay: true,
            },
            cx,
        );
    }

    pub(in crate::workspace) fn clear_workspace_tooltip(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
    ) {
        self.apply_workspace_overlay_intent(
            WorkspaceOverlayIntent::ClearTooltip { id: id.to_string() },
            cx,
        );
    }

    pub(in crate::workspace) fn clear_all_workspace_tooltips(
        &mut self,
        cx: &mut Context<Self>,
    ) -> bool {
        self.overlay.update(cx, |overlay, cx| {
            overlay.apply_intent(WorkspaceOverlayIntent::ClearAllTooltips, cx)
        })
    }

    pub(in crate::workspace) fn apply_workspace_overlay_intent(
        &self,
        intent: WorkspaceOverlayIntent,
        cx: &mut Context<Self>,
    ) -> bool {
        self.overlay
            .update(cx, |overlay, cx| overlay.apply_intent(intent, cx))
    }

    pub(in crate::workspace) fn push_workspace_notice(&self, notice: TerminalNotice, cx: &App) {
        // Producers submit through the Entity-owned channel so the root never
        // retains a second sender or owns delivery lifetime.
        let _ = self.overlay.read(cx).notice_sender().send(notice);
    }

    pub(in crate::workspace) fn apply_workspace_runtime_connection_trace_event(
        &mut self,
        event: ConnectionTraceEvent,
        cx: &mut Context<Self>,
    ) {
        self.apply_workspace_overlay_intent(
            WorkspaceOverlayIntent::ConnectionTraceEvents(vec![event]),
            cx,
        );
    }

    fn cancel_connection_from_status_bar(
        &mut self,
        node_id: &NodeId,
        attempt_id: &str,
        cx: &mut Context<Self>,
    ) {
        if self.active_proxy_connect_waits_for_node(node_id, cx)
            || self
                .connection_flow
                .read(cx)
                .active_proxy_connect_opens_node_terminal(node_id)
        {
            self.cancel_active_proxy_connect_run(cx);
        }
        let disconnected_nodes = self.workspace_runtime.update(cx, |runtime, cx| {
            runtime.disconnect_node_runtime_subtree(node_id, cx)
        });
        for disconnected_node_id in disconnected_nodes {
            if let Some(node) = self.ssh_nodes.get_mut(&disconnected_node_id) {
                node.readiness = NodeReadiness::Disconnected;
            }
        }
        let now = cx.background_executor().now();
        self.overlay.update(cx, |overlay, cx| {
            if overlay.dismiss_connection_trace(attempt_id, now) {
                overlay.schedule_next_deadline(cx);
                cx.notify();
            }
        });
        if self.connection_flow.read(cx).has_queued_proxy_connects() {
            self.enqueue_connection_flow_window_effect(cx);
        }
        cx.notify();
    }

    fn cancel_queued_proxy_connect_from_status_bar(
        &mut self,
        queue_id: u64,
        cx: &mut Context<Self>,
    ) {
        self.connection_flow.update(cx, |flow, cx| {
            flow.cancel_queued_proxy_connect(queue_id, cx);
        });
        cx.notify();
    }

    fn cancel_all_connections_from_status_bar(
        &mut self,
        targets: Vec<(NodeId, String)>,
        cx: &mut Context<Self>,
    ) {
        self.connection_flow.update(cx, |flow, cx| {
            flow.clear_queued_proxy_connects(cx);
        });
        self.cancel_active_proxy_connect_run(cx);
        let now = cx.background_executor().now();
        for (node_id, attempt_id) in targets {
            let disconnected_nodes = self.workspace_runtime.update(cx, |runtime, cx| {
                runtime.disconnect_node_runtime_subtree(&node_id, cx)
            });
            for disconnected_node_id in disconnected_nodes {
                if let Some(node) = self.ssh_nodes.get_mut(&disconnected_node_id) {
                    node.readiness = NodeReadiness::Disconnected;
                }
            }
            self.overlay.update(cx, |overlay, cx| {
                if overlay.dismiss_connection_trace(&attempt_id, now) {
                    overlay.schedule_next_deadline(cx);
                    cx.notify();
                }
            });
        }
        self.connection_queue_expanded = false;
        cx.notify();
    }

    fn retry_connection_from_status_bar(
        &mut self,
        node_id: &NodeId,
        attempt_id: &str,
        cx: &mut Context<Self>,
    ) {
        let now = cx.background_executor().now();
        self.overlay.update(cx, |overlay, cx| {
            if overlay.dismiss_connection_trace(attempt_id, now) {
                overlay.schedule_next_deadline(cx);
                cx.notify();
            }
        });
        self.ensure_node_connection_started(node_id, cx);
        cx.notify();
    }

    fn dismiss_connection_from_status_bar(&mut self, attempt_id: &str, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        self.overlay.update(cx, |overlay, cx| {
            if overlay.dismiss_connection_trace(attempt_id, now) {
                overlay.schedule_next_deadline(cx);
                cx.notify();
            }
        });
    }

    fn connection_action_pill(tokens: &ThemeTokens, label: String) -> gpui::Div {
        oxideterm_gpui_ui::button::button_with(
            tokens,
            label,
            oxideterm_gpui_ui::button::ButtonOptions {
                variant: oxideterm_gpui_ui::button::ButtonVariant::Outline,
                size: oxideterm_gpui_ui::button::ButtonSize::Sm,
                ..Default::default()
            },
        )
        .h(px(20.0))
        .px(px(8.0))
        .rounded_full()
        .text_xs()
    }

    fn render_connection_status_bar_actions(
        &self,
        entry: &overlay::ConnectionTraceBarEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tokens = &self.tokens;
        let node_id = entry.node_id.clone();
        let attempt_id = entry.attempt_id.clone();
        match entry.status {
            ConnectionTraceStatus::Running => {
                let cancel_label = self.i18n.t("common.actions.cancel");
                Self::connection_action_pill(tokens, cancel_label)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _event, _window, cx| {
                            this.cancel_connection_from_status_bar(&node_id, &attempt_id, cx);
                            cx.stop_propagation();
                        }),
                    )
                    .into_any_element()
            }
            ConnectionTraceStatus::Failed => {
                let retry_label = self.i18n.t("common.actions.retry");
                let close_label = self.i18n.t("window_controls.close");
                let retry_node_id = node_id;
                let retry_attempt_id = attempt_id.clone();
                let close_attempt_id = attempt_id;
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(4.0))
                    .child(
                        Self::connection_action_pill(tokens, retry_label).on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _event, _window, cx| {
                                this.retry_connection_from_status_bar(
                                    &retry_node_id,
                                    &retry_attempt_id,
                                    cx,
                                );
                                cx.stop_propagation();
                            }),
                        ),
                    )
                    .child(
                        Self::connection_action_pill(tokens, close_label)
                            .debug_selector(|| "connection-card-close".to_string())
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _event, _window, cx| {
                                    this.dismiss_connection_from_status_bar(&close_attempt_id, cx);
                                    cx.stop_propagation();
                                }),
                            ),
                    )
                    .into_any_element()
            }
            ConnectionTraceStatus::Ready | ConnectionTraceStatus::Cancelled => {
                div().into_any_element()
            }
        }
    }

    fn connection_entry_summary_text(entry: &overlay::ConnectionTraceBarEntry) -> String {
        match entry.status {
            ConnectionTraceStatus::Failed => match entry.detail.as_deref() {
                Some(detail) if !detail.is_empty() => format!("{} · {}", entry.title, detail),
                _ => entry.title.clone(),
            },
            _ => format!("{} · {}", entry.title, entry.status_text),
        }
    }

    fn connection_dot_color(tokens: &ThemeTokens, status: ConnectionTraceStatus) -> u32 {
        match status {
            ConnectionTraceStatus::Running => tokens.ui.accent,
            ConnectionTraceStatus::Ready => tokens.ui.success,
            ConnectionTraceStatus::Failed => tokens.ui.error,
            ConnectionTraceStatus::Cancelled => tokens.ui.text_muted,
        }
    }

    fn render_connection_queue_rows(
        &self,
        entries: &[overlay::ConnectionTraceBarEntry],
        queued_entries: &[crate::workspace::new_connection::QueuedProxyConnectBarEntry],
        cancellable_total: usize,
        running_targets: Vec<(NodeId, String)>,
        wrap_failed_text: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tokens = &self.tokens;
        let mut queue_rows = entries
            .iter()
            .map(|entry| {
                let entry_dot_color = Self::connection_dot_color(tokens, entry.status);
                let entry_text = Self::connection_entry_summary_text(entry);
                let text_el = div()
                    .flex_1()
                    .min_w_0()
                    .text_xs()
                    .text_color(rgb(if entry.status == ConnectionTraceStatus::Failed {
                        tokens.ui.text
                    } else {
                        tokens.ui.text_muted
                    }));
                let text_el = if wrap_failed_text && entry.status == ConnectionTraceStatus::Failed {
                    text_el.child(entry_text)
                } else {
                    text_el.truncate().child(entry_text)
                };
                div()
                    .w_full()
                    .min_h(px(28.0))
                    .py(px(4.0))
                    .px(px(12.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .border_b_1()
                    .border_color(self.workspace_divider_color(tokens.ui.border, 0x80))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .flex_none()
                                    .w(px(5.0))
                                    .h(px(5.0))
                                    .rounded_full()
                                    .bg(rgb(entry_dot_color)),
                            )
                            .child(text_el),
                    )
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .when_some(entry.progress, |row, value| {
                                row.child(div().w(px(72.0)).flex_none().child(
                                    oxideterm_gpui_ui::progress::progress(
                                        tokens,
                                        Some(value),
                                        false,
                                    ),
                                ))
                            })
                            .child(self.render_connection_status_bar_actions(entry, cx)),
                    )
            })
            .collect::<Vec<_>>();
        let queued_stage = self.i18n.t("connections.trace.stage.queued");
        let cancel_label = self.i18n.t("common.actions.cancel");
        for queued in queued_entries {
            let queue_id = queued.queue_id;
            let title = self
                .i18n
                .t("connections.trace.connecting")
                .replace("{{label}}", &queued.title);
            queue_rows.push(
                div()
                    .w_full()
                    .h(px(28.0))
                    .px(px(12.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .border_b_1()
                    .border_color(self.workspace_divider_color(tokens.ui.border, 0x80))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .flex_none()
                                    .w(px(5.0))
                                    .h(px(5.0))
                                    .rounded_full()
                                    .bg(rgb(tokens.ui.text_muted)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_xs()
                                    .text_color(rgb(tokens.ui.text_muted))
                                    .truncate()
                                    .child(format!("{title} · {queued_stage}")),
                            ),
                    )
                    .child(
                        Self::connection_action_pill(tokens, cancel_label.clone()).on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _event, _window, cx| {
                                this.cancel_queued_proxy_connect_from_status_bar(queue_id, cx);
                                cx.stop_propagation();
                            }),
                        ),
                    ),
            );
        }
        let mut list = div()
            .w_full()
            .flex()
            .flex_col()
            .bg(self.workspace_chrome_background(tokens.ui.bg_panel))
            .children(queue_rows);
        if cancellable_total > 1 {
            let cancel_all_label = self.i18n.t("connections.trace.cancel_all");
            list = list.child(
                div()
                    .w_full()
                    .h(px(28.0))
                    .px(px(12.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_end()
                    .border_b_1()
                    .border_color(self.workspace_divider_color(tokens.ui.border, 0xff))
                    .child(
                        oxideterm_gpui_ui::button::button_with(
                            tokens,
                            cancel_all_label,
                            oxideterm_gpui_ui::button::ButtonOptions {
                                variant: oxideterm_gpui_ui::button::ButtonVariant::Ghost,
                                size: oxideterm_gpui_ui::button::ButtonSize::Sm,
                                ..Default::default()
                            },
                        )
                        .h(px(20.0))
                        .px(px(8.0))
                        .text_xs()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _event, _window, cx| {
                                this.cancel_all_connections_from_status_bar(
                                    running_targets.clone(),
                                    cx,
                                );
                                cx.stop_propagation();
                            }),
                        ),
                    ),
            );
        }
        list.into_any_element()
    }

    pub(in crate::workspace) fn render_titlebar_connection_status(
        &self,
        show_connection_cards: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !show_connection_cards {
            return None;
        }
        let entries = self.overlay.read(cx).connection_trace_bar_entries(&self.i18n);
        let queued_entries = self.connection_flow.read(cx).queued_proxy_connect_entries();
        let total_count = entries.len() + queued_entries.len();
        if total_count == 0 {
            return None;
        }
        let tokens = &self.tokens;
        let (dot_color, summary_text, primary_progress, primary_actions) =
            if let Some(primary) = entries.first() {
                (
                    Self::connection_dot_color(tokens, primary.status),
                    Self::connection_entry_summary_text(primary),
                    primary.progress,
                    self.render_connection_status_bar_actions(primary, cx),
                )
            } else {
                let queued = &queued_entries[0];
                let queue_id = queued.queue_id;
                let title = self
                    .i18n
                    .t("connections.trace.connecting")
                    .replace("{{label}}", &queued.title);
                let stage = self.i18n.t("connections.trace.stage.queued");
                let cancel_label = self.i18n.t("common.actions.cancel");
                let cancel_btn = Self::connection_action_pill(tokens, cancel_label)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _event, _window, cx| {
                            this.cancel_queued_proxy_connect_from_status_bar(queue_id, cx);
                            cx.stop_propagation();
                        }),
                    )
                    .into_any_element();
                (
                    tokens.ui.accent,
                    format!("{title} · {stage}"),
                    None,
                    cancel_btn,
                )
            };

        let extra_count = total_count.saturating_sub(1);
        let popover_open = self.connection_queue_expanded;
        let status_group = oxideterm_gpui_ui::surface::semantic_surface(
            tokens,
            oxideterm_gpui_ui::surface::SurfaceOptions::new(
                oxideterm_gpui_ui::surface::SurfaceKind::InsetGroup,
            )
            .padding(oxideterm_gpui_ui::surface::SurfacePadding::None)
            .has_background_image(self.window_background_preferences().is_some()),
        )
        .id("titlebar-connection-status-group")
        .h(px(self.tokens.metrics.titlebar_height - 6.0))
        .min_w_0()
        .px(px(8.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .cursor_pointer()
        // Intercept mouse-down so clicking the status group toggles details
        // instead of initiating a window drag on the titlebar.
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _event, _window, cx| {
                this.connection_queue_expanded = !this.connection_queue_expanded;
                cx.notify();
                cx.stop_propagation();
            }),
        )
        .child(
            div()
                .flex_none()
                .w(px(6.0))
                .h(px(6.0))
                .rounded_full()
                .bg(rgb(dot_color)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_xs()
                .text_color(rgb(tokens.ui.text))
                .truncate()
                .child(summary_text),
        )
        .when_some(primary_progress, |row, value| {
            row.child(
                div()
                    .w(px(44.0))
                    .flex_none()
                    .child(oxideterm_gpui_ui::progress::progress(tokens, Some(value), false)),
            )
        })
        .when(extra_count > 0, |row| {
            row.child(
                div()
                    .flex_none()
                    .px(px(5.0))
                    .h(px(18.0))
                    .rounded_full()
                    .bg(rgb(if popover_open {
                        tokens.ui.bg_active
                    } else {
                        tokens.ui.bg_hover
                    }))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .text_color(rgb(tokens.ui.text_muted))
                    .child(format!("+{extra_count}")),
            )
        })
        .child(primary_actions);

        Some(status_group.into_any_element())
    }

    pub(in crate::workspace) fn render_connection_status_popover(
        &mut self,
        titlebar_visible: bool,
        show_connection_cards: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !titlebar_visible || !show_connection_cards || !self.connection_queue_expanded {
            return None;
        }
        let entries = self.overlay.read(cx).connection_trace_bar_entries(&self.i18n);
        let queued_entries = self.connection_flow.read(cx).queued_proxy_connect_entries();
        if entries.is_empty() && queued_entries.is_empty() {
            self.connection_queue_expanded = false;
            return None;
        }
        let running_targets = entries
            .iter()
            .filter(|entry| entry.status == ConnectionTraceStatus::Running)
            .map(|entry| (entry.node_id.clone(), entry.attempt_id.clone()))
            .collect::<Vec<_>>();
        let cancellable_total = running_targets.len() + queued_entries.len();
        let list = self.render_connection_queue_rows(
            &entries,
            &queued_entries,
            cancellable_total,
            running_targets,
            true,
            cx,
        );
        let panel = oxideterm_gpui_ui::select::select_event_boundary(
            div()
                .w_full()
                .rounded(px(self.tokens.radii.md))
                .border_1()
                .border_color(rgb(self.tokens.ui.border))
                .bg(rgb(self.tokens.ui.bg_elevated))
                .shadow(oxideterm_gpui_ui::theme_overlay_shadow(&self.tokens))
                .overflow_hidden()
                .child(list),
        );
        let viewport_width = f32::from(window.viewport_size().width);
        let left = if cfg!(target_os = "macos") && !window.is_fullscreen() {
            72.0 + self.tokens.spacing.two
        } else {
            self.tokens.spacing.two
        };
        let width = (viewport_width - left - 8.0).clamp(240.0, 460.0);
        let top = (self.window_titlebar_height(window) - 2.0).max(0.0);

        Some(
            deferred(
                div()
                    .id("titlebar-connection-status-popover-backdrop")
                    .absolute()
                    .top_0()
                    .right_0()
                    .bottom_0()
                    .left_0()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _event, _window, cx| {
                            this.connection_queue_expanded = false;
                            cx.notify();
                            cx.stop_propagation();
                        }),
                    )
                    .child(
                        div()
                            .id("titlebar-connection-status-popover")
                            .absolute()
                            .left(px(left))
                            .top(px(top))
                            .w(px(width))
                            .on_mouse_down(MouseButton::Left, |_event, _window, cx| {
                                cx.stop_propagation();
                            })
                            .child(panel),
                    ),
            )
            .with_priority(oxideterm_gpui_ui::modal::TAURI_TOOLTIP_LAYER_PRIORITY)
            .into_any_element(),
        )
    }

    fn render_connection_status_bar(
        &self,
        show_connection_cards: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !show_connection_cards {
            return None;
        }
        let entries = self.overlay.read(cx).connection_trace_bar_entries(&self.i18n);
        let queued_entries = self.connection_flow.read(cx).queued_proxy_connect_entries();
        let total_count = entries.len() + queued_entries.len();
        if total_count == 0 {
            return None;
        }
        let tokens = &self.tokens;

        let (dot_color, border_color, summary_text, primary_progress, primary_actions) =
            if let Some(primary) = entries.first() {
                let dot_color = Self::connection_dot_color(tokens, primary.status);
                let border_color = match primary.status {
                    ConnectionTraceStatus::Failed => tokens.ui.error,
                    _ => tokens.ui.border,
                };
                let summary_text = Self::connection_entry_summary_text(primary);
                (
                    dot_color,
                    border_color,
                    summary_text,
                    primary.progress,
                    self.render_connection_status_bar_actions(primary, cx),
                )
            } else {
                let queued = &queued_entries[0];
                let queue_id = queued.queue_id;
                let title = self
                    .i18n
                    .t("connections.trace.connecting")
                    .replace("{{label}}", &queued.title);
                let stage = self.i18n.t("connections.trace.stage.queued");
                let cancel_label = self.i18n.t("common.actions.cancel");
                let cancel_btn = Self::connection_action_pill(tokens, cancel_label)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _event, _window, cx| {
                            this.cancel_queued_proxy_connect_from_status_bar(queue_id, cx);
                            cx.stop_propagation();
                        }),
                    )
                    .into_any_element();
                (
                    tokens.ui.accent,
                    tokens.ui.border,
                    format!("{title} · {stage}"),
                    None,
                    cancel_btn,
                )
            };

        let extra_count = total_count.saturating_sub(1);
        let queue_expanded = self.connection_queue_expanded && extra_count > 0;
        let running_targets = entries
            .iter()
            .filter(|entry| entry.status == ConnectionTraceStatus::Running)
            .map(|entry| (entry.node_id.clone(), entry.attempt_id.clone()))
            .collect::<Vec<_>>();
        let cancellable_total = running_targets.len() + queued_entries.len();

        let bar = div()
            .w_full()
            .h(px(30.0))
            .px(px(12.0))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            .bg(self.workspace_chrome_background(tokens.ui.bg_panel))
            .border_b_1()
            .border_color(self.workspace_divider_color(border_color, 0xff))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_none()
                            .w(px(6.0))
                            .h(px(6.0))
                            .rounded_full()
                            .bg(rgb(dot_color)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .text_color(rgb(tokens.ui.text))
                            .truncate()
                            .child(summary_text),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .when_some(primary_progress, |row, value| {
                        row.child(
                            div()
                                .w(px(88.0))
                                .flex_none()
                                .child(oxideterm_gpui_ui::progress::progress(tokens, Some(value), false)),
                        )
                    })
                    .when(extra_count > 0, |row| {
                        row.child(
                            oxideterm_gpui_ui::button::button_with(
                                tokens,
                                format!("+{extra_count}"),
                                oxideterm_gpui_ui::button::ButtonOptions {
                                    variant: if queue_expanded {
                                        oxideterm_gpui_ui::button::ButtonVariant::Secondary
                                    } else {
                                        oxideterm_gpui_ui::button::ButtonVariant::Outline
                                    },
                                    size: oxideterm_gpui_ui::button::ButtonSize::Sm,
                                    ..Default::default()
                                },
                            )
                            .h(px(20.0))
                            .px(px(6.0))
                            .text_xs()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _event, _window, cx| {
                                    this.connection_queue_expanded = !this.connection_queue_expanded;
                                    cx.notify();
                                    cx.stop_propagation();
                                }),
                            ),
                        )
                    })
                    .child(primary_actions),
            );

        let mut container = div().w_full().flex().flex_col().child(bar);
        if queue_expanded {
            let list = self.render_connection_queue_rows(
                &entries,
                &queued_entries,
                cancellable_total,
                running_targets,
                false,
                cx,
            );
            container = container.child(list);
        }

        Some(container.into_any_element())
    }
}
