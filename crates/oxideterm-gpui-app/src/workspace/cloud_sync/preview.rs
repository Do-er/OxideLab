// Copyright (C) 2026 AnalyseDeCircuit
// SPDX-License-Identifier: GPL-3.0-only

use super::*;

pub(super) struct CloudSyncUploadSelectionRow {
    label_key: &'static str,
    action: CloudSyncUploadSelectionAction,
    meta: Option<String>,
    checked: bool,
}

impl CloudSyncPageRenderer {
    pub(super) fn render_cloud_sync_fact(
        &self,
        label_key: &str,
        value: String,
        cx: &mut App,
    ) -> AnyElement {
        let label = self.i18n.t(label_key).to_uppercase();
        cloud_sync_fact_card(
            &self.tokens,
            self.render_display_text_with_role(
                SelectableTextRole::NonSelectable,
                "cloud-sync-fact-label",
                label_key,
                label.clone(),
                self.tokens.ui.text_muted,
                cx,
            ),
            self.render_selectable_text(
                crate::workspace::selectable_text::selectable_text_id(
                    "cloud-sync-fact",
                    (&label, &value),
                ),
                value.clone(),
                self.tokens.ui.text,
                cx,
            ),
            cloud_sync_value_prefers_mono(&value),
            Some(self.mono_font_family.clone()),
        )
    }

    fn upload_selection_listener(
        &self,
        action: CloudSyncUploadSelectionAction,
    ) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
        let cloud_sync = self.cloud_sync.clone();
        move |_event, _window, cx| {
            cloud_sync.update(cx, |cloud_sync, cx| {
                if let Some(selection) = cloud_sync.view.upload_selection.as_mut() {
                    selection.apply_action(action.clone());
                    cx.notify();
                }
            });
            cx.stop_propagation();
        }
    }

    fn preview_selection_listener(
        &self,
        action: CloudSyncPreviewSelectionAction,
    ) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
        let cloud_sync = self.cloud_sync.clone();
        move |_event, _window, cx| {
            cloud_sync.update(cx, |cloud_sync, cx| {
                let connection_names = cloud_sync
                    .view
                    .pending_preview
                    .as_ref()
                    .map(cloud_sync_preview_summary)
                    .map(|summary| summary.connection_record_names())
                    .unwrap_or_default();
                if let Some(selection) = cloud_sync.view.preview_selection.as_mut() {
                    selection.apply_action(action.clone(), connection_names);
                    cx.notify();
                }
            });
            cx.stop_propagation();
        }
    }

    pub(super) fn render_pending_preview(&self, busy: bool, cx: &mut App) -> AnyElement {
        let cloud_sync_entity = self.cloud_sync.clone();
        cloud_sync_entity.update(cx, |cloud_sync, cx| {
            let state = cloud_sync.controller.store.state();
            // Render from this borrow; reading the same entity through App would panic.
            let local_file_mode = cloud_sync.view.local_file_mode;
            if let Some(summary) = cloud_sync.view.causal_summary.as_ref() {
                return self.render_causal_preview(
                    summary,
                    &cloud_sync.view.causal_conflicts,
                    &cloud_sync.view.causal_choices,
                    cloud_sync.controller.password_change.is_some(),
                    busy,
                    cx,
                );
            }
            if let Some(preview) = cloud_sync.view.pending_preview.as_ref() {
                self.render_cloud_sync_preview(
                    preview,
                    state,
                    cloud_sync.view.preview_selection.as_ref(),
                    &cloud_sync.view.expanded_preview_groups,
                    local_file_mode,
                    busy,
                    cx,
                )
            } else if let Some(preview) = cloud_sync.view.upload_preview.as_ref() {
                self.render_cloud_sync_upload_preview(
                    preview,
                    state,
                    cloud_sync.view.upload_selection.as_ref(),
                    local_file_mode,
                    busy,
                    cx,
                )
            } else {
                div().into_any_element()
            }
        })
    }

    pub(super) fn render_cloud_sync_preview(
        &self,
        preview: &CloudSyncPendingPreview,
        state: &CloudSyncPersistedState,
        current_selection: Option<&CloudSyncPreviewSelection>,
        expanded_groups: &HashSet<&'static str>,
        local_file_mode: bool,
        busy: bool,
        cx: &mut App,
    ) -> AnyElement {
        let theme = self.tokens.ui;
        let model = cloud_sync_preview_card_model(preview, state, current_selection);
        let title = self.render_display_text_with_role(
            SelectableTextRole::NonSelectable,
            "cloud-sync-preview-title",
            model.copy.title_identity,
            self.i18n.t(model.copy.title_key),
            theme.text_heading,
            cx,
        );
        let warning = model.copy.warning_key.map(|key| self.i18n.t(key));
        let force_upload_available = !local_file_mode
            && (state.auto_upload_blocked_by_conflict
                || state.conflict_details.is_some()
                || state.status == CloudSyncStatus::Conflict);
        let mut actions = vec![self.render_cloud_sync_action_button(
            "plugin.cloud_sync.actions.cancel_preview",
            ButtonVariant::Outline,
            busy,
            {
                let cloud_sync = self.cloud_sync.clone();
                move |_event, _window, cx| {
                    cloud_sync.update(cx, |cloud_sync, cx| {
                        cloud_sync.view.pending_preview = None;
                        cloud_sync.view.preview_selection = None;
                        cloud_sync.view.expanded_preview_groups.clear();
                        cloud_sync.clear_select_focus();
                        cx.notify();
                    });
                    cx.stop_propagation();
                }
            },
        )];
        if force_upload_available && !preview.is_backup() {
            actions.push(self.render_cloud_sync_action_button(
                "plugin.cloud_sync.actions.force_upload",
                ButtonVariant::Destructive,
                busy,
                self.intent_listener(CloudSyncUiIntent::ForceUpload),
            ));
        }
        actions.push(self.render_cloud_sync_action_button(
            model.copy.apply_label_key,
            ButtonVariant::Default,
            busy || !model.can_apply,
            self.intent_listener(CloudSyncUiIntent::ApplyPreview),
        ));

        let mut card =
            oxideterm_gpui_cloud_sync::cloud_sync_card(&self.tokens, self.cloud_sync_has_background())
                .gap(px(12.0))
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_wrap()
                        .items_start()
                        .justify_between()
                        .gap(px(12.0))
                        .child(
                            div()
                                .min_w(px(0.0))
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap(px(3.0))
                                .child(
                                    div()
                                        .text_size(px(self.tokens.metrics.ui_text_sm))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(theme.text_heading))
                                        .child(title),
                                )
                                .when_some(warning, |col, warning| {
                                    col.child(
                                        div()
                                            .text_size(px(self.tokens.metrics.ui_text_xs))
                                            .line_height(px(18.0))
                                            .text_color(rgb(theme.accent))
                                            .child(warning),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap(px(8.0))
                                .children(actions),
                        ),
                );

        let local_snapshot = self.local_snapshot.as_ref().ok().map(Arc::as_ref);
        let apply_diff_items =
            cloud_sync_apply_diff_items(preview, &model.selection, local_snapshot);
        if !apply_diff_items.is_empty() {
            card = card.child(self.render_cloud_sync_section_diff_card(
                "cloud-sync-apply-diff",
                "plugin.cloud_sync.preflight.apply_diff_title",
                &apply_diff_items,
                cx,
            ));
        }
        let field_diff_items =
            cloud_sync_apply_field_diff_items(preview, &model.selection, &self.local_field_diff);
        if !field_diff_items.is_empty() {
            card = card.child(self.render_cloud_sync_apply_field_diff_card(
                &field_diff_items,
                &model.selection,
                cx,
            ));
        }
        card = card.child(self.render_cloud_sync_unified_preview_list(
            preview,
            &model.summary,
            &model.selection,
            expanded_groups,
            cx,
        ));
        card.into_any_element()
    }

    pub(super) fn render_cloud_sync_upload_preview(
        &self,
        remote_preview: &CloudSyncPendingPreview,
        state: &CloudSyncPersistedState,
        upload_selection: Option<&CloudSyncUploadSelection>,
        local_file_mode: bool,
        busy: bool,
        cx: &mut App,
    ) -> AnyElement {
        let theme = self.tokens.ui;
        let title = self.render_display_text_with_role(
            SelectableTextRole::NonSelectable,
            "cloud-sync-upload-preview-title",
            "upload",
            self.i18n.t(if local_file_mode {
                "plugin.cloud_sync.sections.export_preview"
            } else {
                "plugin.cloud_sync.sections.upload_preview"
            }),
            theme.text_heading,
            cx,
        );
        let (selection_rows, raw_scope) = match upload_selection {
            Some(selection) => (
                Some(self.cloud_sync_upload_selection_rows(selection)),
                selection.raw_scope(&state.sync_scope),
            ),
            None => (None, state.sync_scope.clone()),
        };
        let mut body = Vec::new();
        if let Some(selection_rows) = selection_rows {
            body.push(self.render_cloud_sync_upload_selection(&selection_rows, cx));
        }
        if !self.upload_diff_items.is_empty() {
            body.push(self.render_cloud_sync_section_diff_card(
                "cloud-sync-upload-preview-diff",
                "plugin.cloud_sync.preflight.upload_diff_title",
                &self.upload_diff_items,
                cx,
            ));
        }
        let scope = normalize_sync_scope(Some(&raw_scope), &[]);
        let field_diff_items =
            cloud_sync_upload_field_diff_items(remote_preview, &self.local_field_diff, &scope);
        if !field_diff_items.is_empty() {
            body.push(self.render_cloud_sync_upload_field_diff_card(
                &field_diff_items,
                upload_selection,
                cx,
            ));
        }
        let summary = cloud_sync_preview_summary(remote_preview);
        let fact_rows = if matches!(remote_preview, CloudSyncPendingPreview::Structured(_)) {
            Vec::new()
        } else {
            vec![cloud_sync_fact_grid([
                self.render_cloud_sync_fact(
                    "plugin.cloud_sync.preview.connection_count",
                    summary.connections.to_string(),
                    cx,
                ),
                self.render_cloud_sync_fact(
                    "plugin.cloud_sync.preview.quick_commands_label",
                    summary.quick_commands.to_string(),
                    cx,
                ),
            ])]
        };
        let force_upload_available = !local_file_mode
            && (state.auto_upload_blocked_by_conflict
                || state.conflict_details.is_some()
                || state.status == CloudSyncStatus::Conflict);
        let mut actions = vec![self.render_cloud_sync_action_button(
            if local_file_mode {
                "plugin.cloud_sync.actions.export_local"
            } else {
                "plugin.cloud_sync.actions.upload_now"
            },
            ButtonVariant::Default,
            busy,
            self.intent_listener(CloudSyncUiIntent::StartUpload),
        )];
        if force_upload_available {
            actions.push(self.render_cloud_sync_action_button(
                "plugin.cloud_sync.actions.force_upload",
                ButtonVariant::Destructive,
                busy,
                self.intent_listener(CloudSyncUiIntent::ForceUpload),
            ));
        }
        actions.push(self.render_cloud_sync_action_button(
            "plugin.cloud_sync.actions.cancel_preview",
            ButtonVariant::Outline,
            busy,
            {
                let cloud_sync = self.cloud_sync.clone();
                move |_event, _window, cx| {
                    cloud_sync.update(cx, |cloud_sync, cx| {
                        cloud_sync.view.upload_preview = None;
                        cloud_sync.view.upload_selection = None;
                        cloud_sync.clear_select_focus();
                        cx.notify();
                    });
                    cx.stop_propagation();
                }
            },
        ));
        cloud_sync_preview_card(
            &self.tokens,
            self.cloud_sync_has_background(),
            title,
            fact_rows,
            None,
            body,
            cloud_sync_action_grid(actions),
        )
    }

    pub(super) fn render_cloud_sync_remote_sensitive_summary(
        &self,
        preview: &CloudSyncPendingPreview,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let (connections, portable_secrets, has_profile_details) = match preview {
            CloudSyncPendingPreview::Structured(preview) => {
                let Some(preview) = preview.sensitive_credentials_preview.as_ref() else {
                    return None;
                };
                (
                    preview.total_connections,
                    preview.portable_secret_count,
                    !preview.profile_credentials.is_empty(),
                )
            }
            CloudSyncPendingPreview::Legacy { preview, .. } => (
                preview.preview.total_connections,
                preview.metadata.portable_secret_count.unwrap_or(0),
                !preview.preview.profile_credentials.is_empty(),
            ),
        };
        if portable_secrets == 0 && !has_profile_details {
            return None;
        }
        let title = self.render_selectable_text_scoped(
            "cloud-sync-sensitive-summary-title",
            "title",
            self.i18n
                .t("plugin.cloud_sync.preview.sensitive_summary_title"),
            self.tokens.ui.text_heading,
            cx,
        );
        let summary = self.i18n_replace(
            "plugin.cloud_sync.preview.sensitive_remote_summary",
            &[
                ("connections", connections.to_string()),
                ("portableSecrets", portable_secrets.to_string()),
            ],
        );
        let mut rows = vec![cloud_sync_meta_line(self.render_selectable_text_scoped(
            "cloud-sync-sensitive-summary",
            "summary",
            summary,
            self.tokens.ui.text,
            cx,
        ))];
        let details = match preview {
            CloudSyncPendingPreview::Structured(preview) => preview
                .sensitive_credentials_preview
                .as_ref()
                .map(|p| &p.profile_credentials),
            CloudSyncPendingPreview::Legacy { preview, .. } => {
                Some(&preview.preview.profile_credentials)
            }
        };
        let mut owners = std::collections::BTreeMap::new();
        for detail in details.into_iter().flatten() {
            let counts = owners
                .entry(detail.owner.clone())
                .or_insert((0usize, 0usize));
            if detail.cleared {
                counts.1 += 1;
            } else {
                counts.0 += 1;
            }
        }
        for (index, (owner, (stored, cleared))) in owners.into_iter().enumerate() {
            use oxideterm_connections::CredentialOwner;
            let fallback = match &owner {
                CredentialOwner::Totp(id)
                | CredentialOwner::PluginConnection(id)
                | CredentialOwner::Connection(id)
                | CredentialOwner::StandaloneSftp(id)
                | CredentialOwner::Mosh(id)
                | CredentialOwner::RemoteDesktop(id)
                | CredentialOwner::Telnet(id)
                | CredentialOwner::Ftp(id) => id.clone(),
                CredentialOwner::GlobalProxy => self.i18n.t("modals.upstream_proxy.policy"),
            };
            let name = if let CloudSyncPendingPreview::Structured(preview) = preview {
                match &owner {
                    CredentialOwner::PluginConnection(id) => preview
                        .connections_snapshot
                        .as_ref()
                        .and_then(|s| s.plugin_profiles.iter().find(|p| &p.id == id))
                        .map(|p| p.name.clone()),
                    CredentialOwner::Totp(id) => preview
                        .connections_snapshot
                        .as_ref()
                        .and_then(|snapshot| snapshot.totp_credentials.iter().find(|p| &p.id == id))
                        .map(|p| p.name.clone()),
                    CredentialOwner::Connection(id) => preview
                        .connections_snapshot
                        .as_ref()
                        .and_then(|s| s.records.iter().find(|p| &p.id == id))
                        .and_then(|p| p.payload.as_ref())
                        .map(|p| p.name.clone()),
                    CredentialOwner::StandaloneSftp(id) => preview
                        .standalone_sftp_profiles_snapshot
                        .as_ref()
                        .and_then(|s| s.records.iter().find(|p| &p.id == id))
                        .map(|p| p.name.clone()),
                    CredentialOwner::Mosh(id) => preview
                        .mosh_profiles_snapshot
                        .as_ref()
                        .and_then(|s| s.records.iter().find(|p| &p.id == id))
                        .map(|p| p.name.clone()),
                    CredentialOwner::RemoteDesktop(id) => preview
                        .remote_desktop_profiles_snapshot
                        .as_ref()
                        .and_then(|s| s.records.iter().find(|p| &p.id == id))
                        .map(|p| p.name.clone()),
                    CredentialOwner::Telnet(id) => preview
                        .telnet_profiles_snapshot
                        .as_ref()
                        .and_then(|snapshot| snapshot.records.iter().find(|p| &p.id == id))
                        .map(|p| p.name.clone()),
                    CredentialOwner::GlobalProxy => None,
                    CredentialOwner::Ftp(id) => preview
                        .standalone_sftp_profiles_snapshot
                        .as_ref()
                        .and_then(|snapshot| snapshot.ftp.as_ref())
                        .and_then(|snapshot| {
                            snapshot.records.iter().find(|profile| &profile.id == id)
                        })
                        .map(|profile| profile.name.clone()),
                }
                .unwrap_or(fallback)
            } else {
                fallback
            };
            let description = self.i18n_replace(
                "plugin.cloud_sync.preview.profile_credential_actions",
                &[
                    ("name", name),
                    ("stored", stored.to_string()),
                    ("cleared", cleared.to_string()),
                ],
            );
            rows.push(cloud_sync_meta_line(self.render_selectable_text_scoped(
                "cloud-sync-sensitive-owner",
                index,
                description,
                self.tokens.ui.text,
                cx,
            )));
        }
        Some(cloud_sync_status_list(&self.tokens, title, rows))
    }

    pub(super) fn render_cloud_sync_upload_selection(
        &self,
        rows: &[CloudSyncUploadSelectionRow],
        cx: &mut App,
    ) -> AnyElement {
        let title = self.render_selectable_text_scoped(
            "cloud-sync-upload-selection-title",
            "title",
            self.i18n.t("plugin.cloud_sync.preview.upload_scope_title"),
            self.tokens.ui.text_heading,
            cx,
        );
        let mut block = div().flex().flex_col().gap(px(8.0));
        for row in rows {
            let action = row.action.clone();
            block = block.child(self.render_cloud_sync_check_row(
                self.i18n.t(row.label_key),
                row.meta.clone(),
                row.checked,
                false,
                self.upload_selection_listener(action),
                cx,
            ));
        }
        cloud_sync_status_list(&self.tokens, title, [block.into_any_element()])
    }

    fn cloud_sync_upload_selection_rows(
        &self,
        selection: &CloudSyncUploadSelection,
    ) -> Vec<CloudSyncUploadSelectionRow> {
        let row_specs = [
            (
                "plugin.cloud_sync.settings.sync_connections",
                CloudSyncUploadSelectionAction::ToggleConnections,
            ),
            (
                "plugin.cloud_sync.settings.sync_forwards",
                CloudSyncUploadSelectionAction::ToggleForwards,
            ),
            (
                "plugin.cloud_sync.settings.sync_quick_commands",
                CloudSyncUploadSelectionAction::ToggleQuickCommands,
            ),
            (
                "plugin.cloud_sync.settings.sync_serial_profiles",
                CloudSyncUploadSelectionAction::ToggleSerialProfiles,
            ),
            (
                "plugin.cloud_sync.settings.sync_telnet_profiles",
                CloudSyncUploadSelectionAction::ToggleTelnetProfiles,
            ),
            (
                "plugin.cloud_sync.settings.sync_mosh_profiles",
                CloudSyncUploadSelectionAction::ToggleMoshProfiles,
            ),
            (
                "plugin.cloud_sync.settings.sync_remote_desktop_profiles",
                CloudSyncUploadSelectionAction::ToggleRemoteDesktopProfiles,
            ),
            (
                "plugin.cloud_sync.settings.sync_sensitive_credentials",
                CloudSyncUploadSelectionAction::ToggleSensitiveCredentials,
            ),
            (
                "plugin.cloud_sync.settings.sync_app_settings",
                CloudSyncUploadSelectionAction::ToggleAppSettings,
            ),
            (
                "plugin.cloud_sync.settings.sync_plugin_settings",
                CloudSyncUploadSelectionAction::TogglePluginSettings,
            ),
        ];
        row_specs
            .into_iter()
            .filter_map(|(label_key, action)| {
                self.cloud_sync_upload_section_visible(selection, &action)
                    .then(|| CloudSyncUploadSelectionRow {
                        label_key,
                        meta: self.cloud_sync_upload_selection_meta(selection, &action),
                        checked: selection.is_item_checked(&action),
                        action,
                    })
            })
            .collect()
    }

    pub(super) fn cloud_sync_upload_section_visible(
        &self,
        selection: &CloudSyncUploadSelection,
        action: &CloudSyncUploadSelectionAction,
    ) -> bool {
        match action {
            CloudSyncUploadSelectionAction::ToggleConnections => {
                selection.sync_connections || !selection.connection_item_ids.is_empty()
            }
            CloudSyncUploadSelectionAction::ToggleForwards => {
                selection.sync_forwards || !selection.forward_item_ids.is_empty()
            }
            CloudSyncUploadSelectionAction::ToggleQuickCommands => {
                selection.sync_quick_commands || !selection.quick_command_item_ids.is_empty()
            }
            CloudSyncUploadSelectionAction::ToggleSerialProfiles => {
                selection.sync_serial_profiles || !selection.serial_profile_item_ids.is_empty()
            }
            CloudSyncUploadSelectionAction::ToggleTelnetProfiles => {
                selection.sync_telnet_profiles || !selection.telnet_profile_item_ids.is_empty()
            }
            CloudSyncUploadSelectionAction::ToggleMoshProfiles => {
                selection.sync_mosh_profiles || !selection.mosh_profile_item_ids.is_empty()
            }
            CloudSyncUploadSelectionAction::ToggleRemoteDesktopProfiles => {
                selection.sync_remote_desktop_profiles
                    || !selection.remote_desktop_profile_item_ids.is_empty()
            }
            CloudSyncUploadSelectionAction::ToggleSensitiveCredentials => {
                selection.sync_sensitive_credentials
            }
            CloudSyncUploadSelectionAction::ToggleAppSettings => selection.sync_app_settings,
            CloudSyncUploadSelectionAction::TogglePluginSettings => selection.sync_plugin_settings,
            _ => true,
        }
    }

    pub(super) fn cloud_sync_upload_selection_meta(
        &self,
        selection: &CloudSyncUploadSelection,
        action: &CloudSyncUploadSelectionAction,
    ) -> Option<String> {
        let count = match action {
            CloudSyncUploadSelectionAction::ToggleConnections => {
                selection.connection_item_ids.len()
            }
            CloudSyncUploadSelectionAction::ToggleForwards => selection.forward_item_ids.len(),
            CloudSyncUploadSelectionAction::ToggleQuickCommands => {
                selection.quick_command_item_ids.len()
            }
            CloudSyncUploadSelectionAction::ToggleSerialProfiles => {
                selection.serial_profile_item_ids.len()
            }
            CloudSyncUploadSelectionAction::ToggleTelnetProfiles => {
                selection.telnet_profile_item_ids.len()
            }
            CloudSyncUploadSelectionAction::ToggleMoshProfiles => {
                selection.mosh_profile_item_ids.len()
            }
            CloudSyncUploadSelectionAction::ToggleRemoteDesktopProfiles => {
                selection.remote_desktop_profile_item_ids.len()
            }
            CloudSyncUploadSelectionAction::ToggleSensitiveCredentials => {
                return self.upload_sensitive_summary.clone();
            }
            CloudSyncUploadSelectionAction::ToggleAppSettings => {
                selection.selected_app_settings_sections.len()
            }
            _ => 0,
        };
        (count > 0).then(|| {
            self.i18n_replace(
                "plugin.cloud_sync.preview.item_count",
                &[("count", count.to_string())],
            )
        })
    }
}

impl WorkspaceApp {
    pub(super) fn cloud_sync_upload_sensitive_summary(
        &self,
        selection: &CloudSyncUploadSelection,
        cx: &App,
    ) -> Option<String> {
        if !selection.sync_sensitive_credentials {
            return None;
        }
        let connection_ids = self
            .connection_store
            .connections()
            .iter()
            .map(|connection| connection.id.clone())
            .filter(|connection_id| {
                selection.sync_connections
                    && selection
                        .selected_connection_ids
                        .as_ref()
                        .is_none_or(|ids| ids.contains(connection_id))
            })
            .collect::<Vec<_>>();
        let portable_secret_count =
            oxideterm_ai::provider_views(&self.settings_store.settings().ai.providers)
                .into_iter()
                .filter(|provider| {
                    self.ai_entity
                        .read(cx)
                        .key_store()
                        .has_provider_key(&provider.id)
                })
                .count()
                + oxideterm_cloud_sync::profile_credential_count_for_scope(
                    &self.connection_store,
                    self.settings_store.settings(),
                    &oxideterm_cloud_sync::normalize_sync_scope(
                        Some(&selection.raw_scope(&Default::default())),
                        &[],
                    ),
                    &selection.item_filter(),
                );
        let preflight = oxideterm_connections::oxide_file::preflight_export(
            &self.connection_store,
            &connection_ids,
            true,
            true,
            portable_secret_count,
        );
        let summary = self.i18n_replace(
            "plugin.cloud_sync.preview.sensitive_upload_summary",
            &[
                (
                    "passwords",
                    preflight.connections_with_passwords.to_string(),
                ),
                ("keyPassphrases", preflight.key_passphrase_count.to_string()),
                ("managedKeys", preflight.managed_key_count.to_string()),
                (
                    "managedKeyPassphrases",
                    preflight.managed_key_passphrase_count.to_string(),
                ),
                (
                    "portableSecrets",
                    preflight.portable_secret_count.to_string(),
                ),
            ],
        );
        let common_count = if selection.sync_connections
            && selection.selected_connection_ids.is_none()
        {
            self.connection_store
                .list_privilege_credentials(oxideterm_connections::SSH_COMMON_PRIVILEGE_SCOPE_ID)
                .map(|credentials| credentials.len())
                .unwrap_or(0)
        } else {
            0
        };
        Some(if common_count > 0 {
            format!(
                "{summary}\n{}: {common_count}",
                self.i18n
                    .t("settings_view.privilege_credentials.ssh_common_scope")
            )
        } else {
            summary
        })
    }
}

impl CloudSyncPageRenderer {
    pub(super) fn render_cloud_sync_section_diff_card(
        &self,
        identity: &'static str,
        title_key: &'static str,
        items: &[CloudSyncSectionDiffItem],
        cx: &mut App,
    ) -> AnyElement {
        let theme = self.tokens.ui;
        self.render_cloud_sync_section_diff_content(identity, title_key, items, false, cx)
            .rounded(px(self.tokens.radii.md))
            .border_1()
            .border_color(rgba((theme.border << 8) | 0x55))
            .bg(rgba((theme.bg_panel << 8) | 0x5F))
            .p(px(12.0))
            .into_any_element()
    }

    pub(super) fn render_cloud_sync_section_diff_flat(
        &self,
        identity: &'static str,
        title_key: &'static str,
        items: &[CloudSyncSectionDiffItem],
        cx: &mut App,
    ) -> AnyElement {
        self.render_cloud_sync_section_diff_content(identity, title_key, items, true, cx)
            .into_any_element()
    }

    fn render_cloud_sync_section_diff_content(
        &self,
        identity: &'static str,
        title_key: &'static str,
        items: &[CloudSyncSectionDiffItem],
        flat_rows: bool,
        cx: &mut App,
    ) -> Div {
        // Preview dialogs may need their own framed block, while configuration
        // pages reuse the same content inside an existing inspector surface.
        let theme = self.tokens.ui;
        let title = self.render_selectable_text_scoped(
            identity,
            "title",
            self.i18n.t(title_key),
            theme.text_muted,
            cx,
        );
        let rows = items
            .iter()
            .map(|item| self.render_cloud_sync_section_diff_row(item, flat_rows, cx))
            .collect::<Vec<_>>();
        let grid = rows.into_iter().fold(
            div()
                .w_full()
                .min_w(px(0.0))
                .flex()
                .flex_wrap()
                .gap(px(8.0)),
            |grid, row| {
                grid.child(
                    div()
                        .min_w(px(CLOUD_SYNC_SECTION_DIFF_ITEM_MIN_WIDTH))
                        .flex_1()
                        .child(row),
                )
            },
        );
        div()
            .w_full()
            .min_w(px(0.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .text_size(px(self.tokens.metrics.ui_text_xs))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(theme.text_muted))
                    .child(title),
            )
            .child(grid)
    }

    pub(super) fn render_cloud_sync_section_diff_row(
        &self,
        item: &CloudSyncSectionDiffItem,
        flat: bool,
        cx: &mut App,
    ) -> AnyElement {
        let label = self.cloud_sync_diff_label(&item.label);
        let local_status = self
            .i18n
            .t(self.cloud_sync_local_diff_status_key(item.local_status));
        let remote_status = self
            .i18n
            .t(self.cloud_sync_remote_diff_status_key(item.remote_status));
        let theme = self.tokens.ui;
        let count = item.count.map(|count| {
            self.render_display_text_with_role(
                SelectableTextRole::PlainDocument,
                "cloud-sync-section-diff-row",
                (label.clone(), "count"),
                self.i18n_replace(
                    "plugin.cloud_sync.preview.item_count",
                    &[("count", count.to_string())],
                ),
                theme.text_muted,
                cx,
            )
        });
        div()
            .w_full()
            .min_w(px(0.0))
            .py(px(8.0))
            .when(!flat, |row| {
                row.rounded(px(self.tokens.radii.sm))
                    .bg(rgba((theme.bg_card << 8) | 0x66))
                    .px(px(10.0))
            })
            .flex()
            .items_center()
            .gap(px(12.0))
            .child(
                div()
                    .min_w(px(0.0))
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_size(px(self.tokens.metrics.ui_text_sm))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(theme.text))
                            .child(self.render_display_text_with_role(
                                SelectableTextRole::PlainDocument,
                                "cloud-sync-section-diff-row",
                                (label.clone(), "label"),
                                label,
                                theme.text,
                                cx,
                            )),
                    )
                    .when_some(count, |content, count| {
                        content.child(
                            div()
                                .text_size(px(self.tokens.metrics.ui_text_xs))
                                .text_color(rgb(theme.text_muted))
                                .child(count),
                        )
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .justify_end()
                    .gap(px(6.0))
                    .child(self.render_cloud_sync_local_diff_chip(
                        item.local_status,
                        local_status,
                        cx,
                    ))
                    .child(self.render_cloud_sync_remote_diff_chip(
                        item.remote_status,
                        remote_status,
                        cx,
                    )),
            )
            .into_any_element()
    }

    pub(super) fn cloud_sync_diff_label(&self, label: &CloudSyncDiffLabel) -> String {
        match label {
            CloudSyncDiffLabel::Key(key) => self.i18n.t(key),
            CloudSyncDiffLabel::AppSettingsSection(section_id) => {
                cloud_sync_app_settings_section_label_key(section_id)
                    .map(|key| self.i18n.t(key))
                    .unwrap_or_else(|| section_id.clone())
            }
            CloudSyncDiffLabel::PluginSettings(plugin_id) => self.i18n_replace(
                "plugin.cloud_sync.preflight.plugin_settings_item",
                &[("plugin", plugin_id.clone())],
            ),
        }
    }

    pub(super) fn cloud_sync_local_diff_status_key(
        &self,
        status: CloudSyncLocalDiffStatus,
    ) -> &'static str {
        match status {
            CloudSyncLocalDiffStatus::Added => "plugin.cloud_sync.preflight.local_added",
            CloudSyncLocalDiffStatus::Modified => "plugin.cloud_sync.preflight.local_modified",
            CloudSyncLocalDiffStatus::Deleted => "plugin.cloud_sync.preflight.local_deleted",
            CloudSyncLocalDiffStatus::Unchanged => "plugin.cloud_sync.preflight.local_unchanged",
            CloudSyncLocalDiffStatus::Excluded => "plugin.cloud_sync.preflight.local_excluded",
        }
    }

    pub(super) fn cloud_sync_remote_diff_status_key(
        &self,
        status: CloudSyncRemoteDiffStatus,
    ) -> &'static str {
        match status {
            CloudSyncRemoteDiffStatus::Creates => "plugin.cloud_sync.preflight.remote_creates",
            CloudSyncRemoteDiffStatus::Overwrites => {
                "plugin.cloud_sync.preflight.remote_overwrites"
            }
            CloudSyncRemoteDiffStatus::Unchanged => "plugin.cloud_sync.preflight.remote_unchanged",
            CloudSyncRemoteDiffStatus::RemovedByScope => {
                "plugin.cloud_sync.preflight.remote_removed_by_scope"
            }
            CloudSyncRemoteDiffStatus::Excluded => "plugin.cloud_sync.preflight.remote_excluded",
            CloudSyncRemoteDiffStatus::Unknown => "plugin.cloud_sync.preflight.remote_unknown",
        }
    }

    pub(super) fn render_cloud_sync_local_diff_chip(
        &self,
        status: CloudSyncLocalDiffStatus,
        label: String,
        cx: &mut App,
    ) -> AnyElement {
        self.render_cloud_sync_tone_chip(
            local_diff_tone(status),
            self.render_display_text_with_role(
                SelectableTextRole::NonSelectable,
                "cloud-sync-section-diff-chip",
                (self.cloud_sync_local_diff_status_key(status), "local"),
                label,
                local_diff_tone(status).color(&self.tokens),
                cx,
            ),
        )
    }

    pub(super) fn render_cloud_sync_remote_diff_chip(
        &self,
        status: CloudSyncRemoteDiffStatus,
        label: String,
        cx: &mut App,
    ) -> AnyElement {
        self.render_cloud_sync_tone_chip(
            remote_diff_tone(status),
            self.render_display_text_with_role(
                SelectableTextRole::NonSelectable,
                "cloud-sync-section-diff-chip",
                (self.cloud_sync_remote_diff_status_key(status), "remote"),
                label,
                remote_diff_tone(status).color(&self.tokens),
                cx,
            ),
        )
    }

    pub(super) fn render_cloud_sync_health_chip(
        &self,
        status: CloudSyncHealthStatus,
        label: String,
        cx: &mut App,
    ) -> AnyElement {
        self.render_cloud_sync_tone_chip(
            health_tone(status),
            self.render_display_text_with_role(
                SelectableTextRole::NonSelectable,
                "cloud-sync-health-chip",
                (self.cloud_sync_health_status_key(status), "status"),
                label,
                health_tone(status).color(&self.tokens),
                cx,
            ),
        )
    }

    pub(super) fn render_cloud_sync_tone_chip(
        &self,
        tone: CloudSyncTone,
        label: AnyElement,
    ) -> AnyElement {
        status_pill_element(
            &self.tokens,
            label,
            StatusPillOptions::new(cloud_sync_status_tone(tone)).compact(),
        )
        .into_any_element()
    }

    pub(super) fn render_cloud_sync_apply_field_diff_card(
        &self,
        items: &[CloudSyncFieldDiffItem],
        selection: &CloudSyncPreviewSelection,
        cx: &mut App,
    ) -> AnyElement {
        let title = self.render_selectable_text_scoped(
            "cloud-sync-apply-field-diff",
            "title",
            self.i18n.t("plugin.cloud_sync.field_diff.title"),
            self.tokens.ui.text_heading,
            cx,
        );
        let rows = items
            .iter()
            .map(|item| self.render_cloud_sync_apply_field_diff_item(item, selection, cx));
        cloud_sync_status_list(&self.tokens, title, rows)
    }

    pub(super) fn render_cloud_sync_apply_field_diff_item(
        &self,
        item: &CloudSyncFieldDiffItem,
        selection: &CloudSyncPreviewSelection,
        cx: &mut App,
    ) -> AnyElement {
        let Some(action) = self.cloud_sync_apply_action_for_field_item(item) else {
            return self.render_cloud_sync_field_diff_item(item, cx);
        };
        let checked = self.cloud_sync_apply_field_item_checked(selection, &action);
        let label = self.cloud_sync_field_diff_item_name(item);
        let meta = Some(
            self.i18n_replace(
                "plugin.cloud_sync.field_diff.item_action_meta",
                &[
                    ("section", self.i18n.t(item.section_label_key)),
                    (
                        "status",
                        self.i18n
                            .t(self.cloud_sync_field_diff_status_key(item.status)),
                    ),
                ],
            ),
        );
        self.render_cloud_sync_check_row(
            label,
            meta,
            checked,
            false,
            self.preview_selection_listener(action),
            cx,
        )
    }

    pub(super) fn cloud_sync_apply_action_for_field_item(
        &self,
        item: &CloudSyncFieldDiffItem,
    ) -> Option<CloudSyncPreviewSelectionAction> {
        match item.section_label_key {
            "plugin.cloud_sync.settings.sync_connections" => Some(
                CloudSyncPreviewSelectionAction::ToggleConnectionItem(item.item_key.clone()),
            ),
            "plugin.cloud_sync.settings.sync_forwards" => Some(
                CloudSyncPreviewSelectionAction::ToggleForwardItem(item.item_key.clone()),
            ),
            "plugin.cloud_sync.settings.sync_quick_commands" => Some(
                CloudSyncPreviewSelectionAction::ToggleQuickCommandItem(item.item_key.clone()),
            ),
            "plugin.cloud_sync.settings.sync_serial_profiles" => Some(
                CloudSyncPreviewSelectionAction::ToggleSerialProfileItem(item.item_key.clone()),
            ),
            "plugin.cloud_sync.settings.sync_telnet_profiles" => Some(
                CloudSyncPreviewSelectionAction::ToggleTelnetProfileItem(item.item_key.clone()),
            ),
            "plugin.cloud_sync.settings.sync_app_settings" => Some(
                CloudSyncPreviewSelectionAction::ToggleAppSettingsSection(item.item_key.clone()),
            ),
            _ => None,
        }
    }

    pub(super) fn cloud_sync_apply_field_item_checked(
        &self,
        selection: &CloudSyncPreviewSelection,
        action: &CloudSyncPreviewSelectionAction,
    ) -> bool {
        match action {
            CloudSyncPreviewSelectionAction::ToggleConnectionItem(id) => {
                selection.selected_connection_ids.contains(id)
            }
            CloudSyncPreviewSelectionAction::ToggleForwardItem(id) => {
                selection.selected_forward_ids.contains(id)
            }
            CloudSyncPreviewSelectionAction::ToggleQuickCommandItem(id) => {
                selection.selected_quick_command_ids.contains(id)
            }
            CloudSyncPreviewSelectionAction::ToggleSerialProfileItem(id) => {
                selection.selected_serial_profile_ids.contains(id)
            }
            CloudSyncPreviewSelectionAction::ToggleTelnetProfileItem(id) => {
                selection.selected_telnet_profile_ids.contains(id)
            }
            CloudSyncPreviewSelectionAction::ToggleAppSettingsSection(id) => {
                selection.selected_app_settings_sections.contains(id)
            }
            _ => true,
        }
    }

    pub(super) fn render_cloud_sync_upload_field_diff_card(
        &self,
        items: &[CloudSyncFieldDiffItem],
        selection: Option<&CloudSyncUploadSelection>,
        cx: &mut App,
    ) -> AnyElement {
        let title = self.render_selectable_text_scoped(
            "cloud-sync-upload-field-diff",
            "title",
            self.i18n.t("plugin.cloud_sync.field_diff.title"),
            self.tokens.ui.text_heading,
            cx,
        );
        let rows = items
            .iter()
            .map(|item| self.render_cloud_sync_upload_field_diff_item(item, selection, cx));
        cloud_sync_status_list(&self.tokens, title, rows)
    }

    pub(super) fn render_cloud_sync_upload_field_diff_item(
        &self,
        item: &CloudSyncFieldDiffItem,
        selection: Option<&CloudSyncUploadSelection>,
        cx: &mut App,
    ) -> AnyElement {
        let Some(action) = self.cloud_sync_upload_action_for_field_item(item) else {
            return self.render_cloud_sync_field_diff_item(item, cx);
        };
        let checked = selection.is_none_or(|selection| selection.is_item_checked(&action));
        let label = self.cloud_sync_field_diff_item_name(item);
        let meta = Some(
            self.i18n_replace(
                "plugin.cloud_sync.field_diff.item_action_meta",
                &[
                    ("section", self.i18n.t(item.section_label_key)),
                    (
                        "status",
                        self.i18n
                            .t(self.cloud_sync_field_diff_status_key(item.status)),
                    ),
                ],
            ),
        );
        self.render_cloud_sync_check_row(
            label,
            meta,
            checked,
            false,
            self.upload_selection_listener(action),
            cx,
        )
    }

    pub(super) fn cloud_sync_upload_action_for_field_item(
        &self,
        item: &CloudSyncFieldDiffItem,
    ) -> Option<CloudSyncUploadSelectionAction> {
        match item.section_label_key {
            "plugin.cloud_sync.settings.sync_connections" => Some(
                CloudSyncUploadSelectionAction::ToggleConnectionItem(item.item_key.clone()),
            ),
            "plugin.cloud_sync.settings.sync_forwards" => Some(
                CloudSyncUploadSelectionAction::ToggleForwardItem(item.item_key.clone()),
            ),
            "plugin.cloud_sync.settings.sync_quick_commands" => Some(
                CloudSyncUploadSelectionAction::ToggleQuickCommandItem(item.item_key.clone()),
            ),
            "plugin.cloud_sync.settings.sync_serial_profiles" => Some(
                CloudSyncUploadSelectionAction::ToggleSerialProfileItem(item.item_key.clone()),
            ),
            "plugin.cloud_sync.settings.sync_telnet_profiles" => Some(
                CloudSyncUploadSelectionAction::ToggleTelnetProfileItem(item.item_key.clone()),
            ),
            "plugin.cloud_sync.settings.sync_app_settings" => Some(
                CloudSyncUploadSelectionAction::ToggleAppSettingsSection(item.item_key.clone()),
            ),
            _ => None,
        }
    }

    pub(super) fn render_cloud_sync_field_diff_item(
        &self,
        item: &CloudSyncFieldDiffItem,
        cx: &mut App,
    ) -> AnyElement {
        let theme = self.tokens.ui;
        let status_key = self.cloud_sync_field_diff_status_key(item.status);
        let item_name = self.cloud_sync_field_diff_item_name(item);
        let fields =
            item.fields
                .iter()
                .fold(div().flex().flex_col().gap(px(2.0)), |fields, field| {
                    let mut field_text = self.i18n_replace(
                        "plugin.cloud_sync.field_diff.field_change",
                        &[
                            ("field", self.i18n.t(field.label_key)),
                            (
                                "before",
                                self.cloud_sync_field_diff_value(field.before.as_deref()),
                            ),
                            (
                                "after",
                                self.cloud_sync_field_diff_value(field.after.as_deref()),
                            ),
                        ],
                    );
                    if let Some(outcome) = field.merge_outcome {
                        field_text.push_str(" · ");
                        field_text.push_str(
                            &self
                                .i18n
                                .t(self.cloud_sync_field_merge_outcome_key(outcome)),
                        );
                    }
                    fields.child(
                        div()
                            .text_size(px(self.tokens.metrics.ui_text_xs))
                            .line_height(px(18.0))
                            .text_color(rgb(theme.text_muted))
                            .child(field_text),
                    )
                });
        let detail = div()
            .min_w(px(0.0))
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(
                div()
                    .text_size(px(self.tokens.metrics.ui_text_xs))
                    .text_color(rgb(theme.text_muted))
                    .child(self.i18n.t(item.section_label_key)),
            )
            .when(!item.fields.is_empty(), |detail| detail.child(fields));
        cloud_sync_status_row(
            &self.tokens,
            self.render_display_text_with_role(
                SelectableTextRole::PlainDocument,
                "cloud-sync-field-diff-row",
                (item.section_label_key, item.item_name.as_str(), "label"),
                item_name,
                self.tokens.ui.text,
                cx,
            ),
            Some(detail.into_any_element()),
            self.render_display_text_with_role(
                SelectableTextRole::NonSelectable,
                "cloud-sync-field-diff-row",
                (item.section_label_key, item.item_name.as_str(), "status"),
                self.i18n.t(status_key),
                self.tokens.ui.accent,
                cx,
            ),
            true,
        )
    }

    pub(super) fn cloud_sync_field_diff_item_name(&self, item: &CloudSyncFieldDiffItem) -> String {
        if item.section_label_key == "plugin.cloud_sync.settings.sync_app_settings" {
            cloud_sync_app_settings_section_label_key(&item.item_name)
                .map(|key| self.i18n.t(key))
                .unwrap_or_else(|| item.item_name.clone())
        } else {
            item.item_name.clone()
        }
    }

    pub(super) fn cloud_sync_field_diff_status_key(
        &self,
        status: CloudSyncFieldDiffStatus,
    ) -> &'static str {
        match status {
            CloudSyncFieldDiffStatus::Added => "plugin.cloud_sync.field_diff.status_added",
            CloudSyncFieldDiffStatus::Modified => "plugin.cloud_sync.field_diff.status_modified",
            CloudSyncFieldDiffStatus::Deleted => "plugin.cloud_sync.field_diff.status_deleted",
        }
    }

    pub(super) fn cloud_sync_field_merge_outcome_key(
        &self,
        outcome: CloudSyncFieldMergeOutcome,
    ) -> &'static str {
        match outcome {
            CloudSyncFieldMergeOutcome::Remote => "plugin.cloud_sync.field_diff.outcome_remote",
            CloudSyncFieldMergeOutcome::Local => "plugin.cloud_sync.field_diff.outcome_local",
            CloudSyncFieldMergeOutcome::Merged => "plugin.cloud_sync.field_diff.outcome_merged",
            CloudSyncFieldMergeOutcome::ConflictLocal => {
                "plugin.cloud_sync.field_diff.outcome_conflict_local"
            }
            CloudSyncFieldMergeOutcome::ConflictRemote => {
                "plugin.cloud_sync.field_diff.outcome_conflict_remote"
            }
        }
    }

    pub(super) fn cloud_sync_field_diff_value(&self, value: Option<&str>) -> String {
        match value {
            Some(CLOUD_SYNC_FIELD_REDACTED_VALUE) => {
                self.i18n.t("plugin.cloud_sync.field_diff.redacted")
            }
            Some(value) if !value.trim().is_empty() => value.to_string(),
            _ => self.i18n.t("plugin.cloud_sync.field_diff.empty_value"),
        }
    }

    pub(super) fn render_cloud_sync_unified_preview_list(
        &self,
        preview: &CloudSyncPendingPreview,
        summary: &CloudSyncPreviewSummary,
        selection: &CloudSyncPreviewSelection,
        expanded_groups: &HashSet<&'static str>,
        cx: &mut App,
    ) -> AnyElement {
        let theme = self.tokens.ui;
        let mut rows = Vec::new();

        // 1. Connections (+ inline collapsible action sub-groups)
        if summary.connections > 0 || summary.standalone_sftp_profiles > 0 {
            let grouped = summary
                .grouped_records()
                .into_iter()
                .filter(|(_, records)| !records.is_empty())
                .collect::<Vec<_>>();
            let has_details = !grouped.is_empty();
            let expanded = has_details && expanded_groups.contains("section:connections");
            let summary_meta = grouped
                .iter()
                .map(|(action, records)| {
                    format!(
                        "{} {}",
                        self.i18n.t(match *action {
                            "import" => "plugin.cloud_sync.preview.will_import",
                            "merge" => "plugin.cloud_sync.preview.will_merge",
                            "replace" => "plugin.cloud_sync.preview.will_replace",
                            "skip" => "plugin.cloud_sync.preview.will_skip",
                            "rename" => "plugin.cloud_sync.preview.will_rename",
                            _ => "plugin.cloud_sync.preview.records_header",
                        }),
                        records.len()
                    )
                })
                .collect::<Vec<_>>()
                .join(" · ");
            let total_connections = summary.connections + summary.standalone_sftp_profiles;
            let label = self.i18n_replace(
                "plugin.cloud_sync.preview.toggle_connections",
                &[("count", total_connections.to_string())],
            );
            let details = expanded.then(|| {
                div()
                    .pl(px(22.0))
                    .pt(px(6.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .children(grouped.into_iter().map(|(action, records)| {
                        self.render_cloud_sync_record_group(
                            action,
                            &records,
                            selection,
                            expanded_groups.contains(action),
                            cx,
                        )
                    }))
                    .into_any_element()
            });
            rows.push(self.render_cloud_sync_accordion_row(
                selection.import_connections,
                false,
                label,
                (!summary_meta.is_empty()).then_some(summary_meta),
                has_details.then_some("section:connections"),
                expanded,
                self.preview_selection_listener(CloudSyncPreviewSelectionAction::ToggleConnections),
                details,
            ));
        }

        // 2. Port forwards (+ inline collapsible rules list)
        if summary.forwards > 0 {
            let has_details = !summary.forward_details.is_empty();
            let expanded = has_details && expanded_groups.contains("section:forwards");
            let label = self.i18n_replace(
                "plugin.cloud_sync.preview.toggle_forwards",
                &[("count", summary.forwards.to_string())],
            );
            let details = expanded.then(|| {
                let model = cloud_sync_forward_detail_rows(&summary.forward_details);
                div()
                    .pl(px(22.0))
                    .pt(px(6.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .children(model.rows.into_iter().map(|row| {
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .text_size(px(self.tokens.metrics.ui_text_xs))
                            .child(
                                div()
                                    .font_family(self.mono_font_family.clone())
                                    .text_color(rgb(theme.text))
                                    .child(row.title),
                            )
                            .child(div().text_color(rgb(theme.text_muted)).child(row.meta))
                            .into_any_element()
                    }))
                    .into_any_element()
            });
            rows.push(self.render_cloud_sync_accordion_row(
                selection.import_forwards,
                false,
                label,
                None,
                has_details.then_some("section:forwards"),
                expanded,
                self.preview_selection_listener(CloudSyncPreviewSelectionAction::ToggleForwards),
                details,
            ));
        }

        // 3. Simple count-only categories (no empty chevron)
        for (count, key, checked, action) in [
            (
                summary.quick_commands,
                "plugin.cloud_sync.preview.toggle_quick_commands",
                selection.import_quick_commands,
                CloudSyncPreviewSelectionAction::ToggleQuickCommands,
            ),
            (
                summary.serial_profiles,
                "plugin.cloud_sync.preview.toggle_serial_profiles",
                selection.import_serial_profiles,
                CloudSyncPreviewSelectionAction::ToggleSerialProfiles,
            ),
            (
                summary.telnet_profiles,
                "plugin.cloud_sync.preview.toggle_telnet_profiles",
                selection.import_telnet_profiles,
                CloudSyncPreviewSelectionAction::ToggleTelnetProfiles,
            ),
            (
                summary.mosh_profiles,
                "plugin.cloud_sync.preview.toggle_mosh_profiles",
                selection.import_mosh_profiles,
                CloudSyncPreviewSelectionAction::ToggleMoshProfiles,
            ),
            (
                summary.remote_desktop_profiles,
                "plugin.cloud_sync.preview.toggle_remote_desktop_profiles",
                selection.import_remote_desktop_profiles,
                CloudSyncPreviewSelectionAction::ToggleRemoteDesktopProfiles,
            ),
        ] {
            if count > 0 {
                rows.push(self.render_cloud_sync_accordion_row(
                    checked,
                    false,
                    self.i18n_replace(key, &[("count", count.to_string())]),
                    None,
                    None,
                    false,
                    self.preview_selection_listener(action),
                    None,
                ));
            }
        }

        // 4. Sensitive credentials (names & types only, never secret values)
        if summary.sensitive_credentials > 0 {
            let has_named_entries = !summary.credential_entries.is_empty();
            let sensitive_details_card =
                self.render_cloud_sync_remote_sensitive_summary(preview, cx);
            let has_details = has_named_entries || sensitive_details_card.is_some();
            let expanded = has_details && expanded_groups.contains("section:sensitive");
            let label = self.i18n_replace(
                "plugin.cloud_sync.preview.toggle_sensitive_credentials",
                &[("count", summary.sensitive_credentials.to_string())],
            );
            let details = expanded.then(|| {
                let mut col = div()
                    .pl(px(22.0))
                    .pt(px(6.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0));
                for entry in &summary.credential_entries {
                    let kind_label = self.cloud_sync_credential_kind_label(&entry.kind);
                    let name_text = match entry.owner_name.as_deref() {
                        Some(owner) if !owner.trim().is_empty() => {
                            format!("{} · {owner}", entry.name)
                        }
                        _ => entry.name.clone(),
                    };
                    col = col.child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .text_size(px(self.tokens.metrics.ui_text_xs))
                            .child(div().text_color(rgb(theme.text)).child(kind_label))
                            .child(
                                div()
                                    .text_color(rgb(theme.text_muted))
                                    .child(name_text),
                            ),
                    );
                }
                if let Some(extra) = sensitive_details_card {
                    col = col.child(extra);
                }
                col.into_any_element()
            });
            rows.push(self.render_cloud_sync_accordion_row(
                selection.import_sensitive_credentials,
                false,
                label,
                None,
                has_details.then_some("section:sensitive"),
                expanded,
                self.preview_selection_listener(
                    CloudSyncPreviewSelectionAction::ToggleSensitiveCredentials,
                ),
                details,
            ));
        }

        // 5. App settings (expanded by default)
        if summary.has_app_settings {
            let has_details = !summary.app_settings_sections.is_empty();
            let expanded = has_details && expanded_groups.contains("section:app_settings");
            let details = expanded.then(|| {
                div()
                    .pl(px(22.0))
                    .pt(px(6.0))
                    .grid()
                    .grid_cols(2)
                    .gap(px(6.0))
                    .children(summary.app_settings_sections.iter().map(|section| {
                        let label = cloud_sync_app_settings_section_label_key(&section.id)
                            .map(|key| self.i18n.t(key))
                            .unwrap_or_else(|| section.id.clone());
                        let meta = self.i18n_replace(
                            "plugin.cloud_sync.preview.section_field_count",
                            &[("count", section.field_count.to_string())],
                        );
                        self.render_cloud_sync_check_row(
                            label,
                            Some(meta),
                            selection.import_app_settings
                                && selection
                                    .selected_app_settings_sections
                                    .contains(&section.id),
                            !selection.import_app_settings,
                            self.preview_selection_listener(
                                CloudSyncPreviewSelectionAction::ToggleAppSettingsSection(
                                    section.id.clone(),
                                ),
                            ),
                            cx,
                        )
                    }))
                    .into_any_element()
            });
            rows.push(self.render_cloud_sync_accordion_row(
                selection.import_app_settings,
                false,
                self.i18n.t("plugin.cloud_sync.preview.toggle_app_settings"),
                has_details.then(|| summary.app_settings_sections.len().to_string()),
                has_details.then_some("section:app_settings"),
                expanded,
                self.preview_selection_listener(CloudSyncPreviewSelectionAction::ToggleAppSettings),
                details,
            ));
        }

        // 6. Plugin settings
        if summary.plugin_settings_count > 0 {
            let has_details = !summary.plugin_settings_by_plugin.is_empty();
            let expanded = has_details && expanded_groups.contains("section:plugin_settings");
            let label = self.i18n_replace(
                "plugin.cloud_sync.preview.toggle_plugin_settings",
                &[("count", summary.plugin_settings_count.to_string())],
            );
            let details = expanded.then(|| {
                div()
                    .pl(px(22.0))
                    .pt(px(6.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .children(summary.plugin_settings_by_plugin.iter().map(
                        |(plugin_id, count)| {
                            let meta = self.i18n_replace(
                                "plugin.cloud_sync.preview.plugin_settings",
                                &[("count", count.to_string())],
                            );
                            self.render_cloud_sync_check_row(
                                plugin_id.clone(),
                                Some(meta),
                                selection.import_plugin_settings
                                    && selection.selected_plugin_ids.contains(plugin_id),
                                !selection.import_plugin_settings,
                                self.preview_selection_listener(
                                    CloudSyncPreviewSelectionAction::TogglePlugin(
                                        plugin_id.clone(),
                                    ),
                                ),
                                cx,
                            )
                        },
                    ))
                    .into_any_element()
            });
            rows.push(self.render_cloud_sync_accordion_row(
                selection.import_plugin_settings,
                false,
                label,
                None,
                has_details.then_some("section:plugin_settings"),
                expanded,
                self.preview_selection_listener(
                    CloudSyncPreviewSelectionAction::TogglePluginSettings,
                ),
                details,
            ));
        }

        let mut list = div()
            .w_full()
            .min_w(px(0.0))
            .rounded(px(self.tokens.radii.md))
            .border_1()
            .border_color(rgba((theme.border << 8) | 0x5C))
            .bg(rgb(theme.bg_panel))
            .flex()
            .flex_col();
        for (index, row) in rows.into_iter().enumerate() {
            if index > 0 {
                list = list.child(div().w_full().h(px(1.0)).bg(rgba((theme.border << 8) | 0x40)));
            }
            list = list.child(row);
        }
        list.into_any_element()
    }

    fn cloud_sync_credential_kind_label(&self, kind: &str) -> String {
        match kind {
            "account" => self
                .i18n
                .t("plugin.cloud_sync.preview.credential_kind_account"),
            "privilege" => self
                .i18n
                .t("plugin.cloud_sync.preview.credential_kind_privilege"),
            "totp" => self
                .i18n
                .t("plugin.cloud_sync.preview.credential_kind_totp"),
            "ai_provider_key" => self
                .i18n
                .t("plugin.cloud_sync.preview.credential_kind_ai_provider_key"),
            other => other.to_string(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_cloud_sync_accordion_row(
        &self,
        checked: bool,
        disabled: bool,
        label: String,
        meta: Option<String>,
        expand_key: Option<&'static str>,
        expanded: bool,
        on_toggle_check: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
        details: Option<AnyElement>,
    ) -> AnyElement {
        let theme = self.tokens.ui;
        let checkbox = div()
            .flex()
            .items_center()
            .justify_center()
            .cursor(if disabled {
                CursorStyle::OperationNotAllowed
            } else {
                CursorStyle::PointingHand
            })
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                if !disabled {
                    on_toggle_check(event, window, cx);
                }
                cx.stop_propagation();
            })
            .child(
                div()
                    .size(px(16.0))
                    .rounded(px(999.0))
                    .border_1()
                    .border_color(if checked {
                        rgb(theme.accent)
                    } else {
                        rgb(theme.border)
                    })
                    .when(checked, |mark| mark.bg(rgb(theme.accent)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(checked, |mark| {
                        mark.child(Self::render_lucide_icon(
                            LucideIcon::Check,
                            11.0,
                            rgb(theme.bg),
                        ))
                    }),
            );

        let mut header_body = div()
            .flex_1()
            .min_w(px(0.0))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                div()
                    .min_w(px(0.0))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(if expand_key.is_some() {
                        Self::render_lucide_icon(
                            if expanded {
                                LucideIcon::ChevronDown
                            } else {
                                LucideIcon::ChevronRight
                            },
                            14.0,
                            rgb(theme.text_muted),
                        )
                        .into_any_element()
                    } else {
                        div().w(px(14.0)).flex_shrink_0().into_any_element()
                    })
                    .child(
                        div()
                            .text_size(px(self.tokens.metrics.ui_text_sm))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(if disabled {
                                theme.text_muted
                            } else {
                                theme.text
                            }))
                            .child(label),
                    ),
            )
            .when_some(meta, |row, meta| {
                row.child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(self.tokens.metrics.ui_text_xs))
                        .text_color(rgb(theme.text_muted))
                        .child(meta),
                )
            });

        if let Some(key) = expand_key {
            let cloud_sync = self.cloud_sync.clone();
            header_body = header_body
                .cursor(CursorStyle::PointingHand)
                .on_mouse_down(MouseButton::Left, move |_event, _window, cx| {
                    cloud_sync.update(cx, |cloud_sync, cx| {
                        if !cloud_sync.view.expanded_preview_groups.remove(key) {
                            cloud_sync.view.expanded_preview_groups.insert(key);
                        }
                        cx.notify();
                    });
                    cx.stop_propagation();
                });
        }

        div()
            .w_full()
            .min_w(px(0.0))
            .p(px(10.0))
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(checkbox)
                    .child(header_body),
            )
            .when_some(details, |row, details| row.child(details))
            .into_any_element()
    }

    pub(super) fn render_cloud_sync_check_row(
        &self,
        label: String,
        meta: Option<String>,
        checked: bool,
        disabled: bool,
        listener: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
        cx: &mut App,
    ) -> AnyElement {
        let theme = self.tokens.ui;
        let label_key = label.clone();
        // Preview rows toggle on the row, matching Tauri checkbox row select-none labels.
        cloud_sync_check_row(
            &self.tokens,
            checked,
            disabled,
            self.render_display_text_with_role(
                SelectableTextRole::NonSelectable,
                "cloud-sync-preview-check-label",
                label_key,
                label,
                if disabled {
                    theme.text_muted
                } else {
                    theme.text
                },
                cx,
            ),
            meta.map(|meta| {
                let meta_key = meta.clone();
                self.render_display_text_with_role(
                    SelectableTextRole::NonSelectable,
                    "cloud-sync-preview-check-meta",
                    meta_key,
                    meta,
                    theme.text_muted,
                    cx,
                )
            }),
            listener,
        )
    }

    pub(super) fn render_cloud_sync_record_group(
        &self,
        action: &'static str,
        records: &[CloudSyncPreviewRecord],
        selection: &CloudSyncPreviewSelection,
        expanded: bool,
        cx: &mut App,
    ) -> AnyElement {
        let model = cloud_sync_preview_record_group_model(action, records, selection);
        let theme = self.tokens.ui;
        let count = model.rows.len();
        let header = div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .cursor(CursorStyle::PointingHand)
            .on_mouse_down(MouseButton::Left, {
                let cloud_sync = self.cloud_sync.clone();
                move |_event, _window, cx| {
                    cloud_sync.update(cx, |cloud_sync, cx| {
                        if !cloud_sync.view.expanded_preview_groups.remove(action) {
                            cloud_sync.view.expanded_preview_groups.insert(action);
                        }
                        cx.notify();
                    });
                    cx.stop_propagation();
                }
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(Self::render_lucide_icon(
                        if expanded {
                            LucideIcon::ChevronDown
                        } else {
                            LucideIcon::ChevronRight
                        },
                        14.0,
                        rgb(theme.text_muted),
                    ))
                    .child(
                        div()
                            .text_size(px(self.tokens.metrics.ui_text_xs))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(theme.text_heading))
                            .child(self.i18n.t(model.title_key)),
                    ),
            )
            .child(
                div()
                    .text_size(px(self.tokens.metrics.ui_text_xs))
                    .text_color(rgb(theme.text_muted))
                    .child(count.to_string()),
            );

        let mut block =
            oxideterm_gpui_cloud_sync::cloud_sync_preview_block(&self.tokens, header.into_any_element());
        if expanded {
            for row in model.rows {
                match row {
                    CloudSyncPreviewRecordRow::Connection {
                        record,
                        checked,
                        disabled,
                    } => {
                        let name = record.name.clone();
                        let meta = Some(self.format_cloud_sync_preview_record(&record));
                        block = block.child(self.render_cloud_sync_check_row(
                            record.name.clone(),
                            meta,
                            checked,
                            disabled,
                            {
                                let cloud_sync = self.cloud_sync.clone();
                                move |_event, _window, cx| {
                                    cloud_sync.update(cx, |cloud_sync, cx| {
                                        if let Some(selection) =
                                            cloud_sync.view.preview_selection.as_mut()
                                        {
                                            if !selection.selected_connection_names.remove(&name) {
                                                selection
                                                    .selected_connection_names
                                                    .insert(name.clone());
                                            }
                                            cx.notify();
                                        }
                                    });
                                    cx.stop_propagation();
                                }
                            },
                            cx,
                        ));
                    }
                    CloudSyncPreviewRecordRow::Item { record } => {
                        let meta = Some(self.format_cloud_sync_preview_record(&record));
                        block =
                            block.child(self.render_cloud_sync_list_item(record.name, meta, cx));
                    }
                }
            }
        }
        block.into_any_element()
    }

    pub(super) fn render_cloud_sync_list_item(
        &self,
        title: String,
        meta: Option<String>,
        cx: &mut App,
    ) -> AnyElement {
        let theme = self.tokens.ui;
        let mono = cloud_sync_value_prefers_mono(&title);
        cloud_sync_list_item(
            &self.tokens,
            self.render_selectable_text_scoped(
                "cloud-sync-list-title",
                title.clone(),
                title,
                theme.text,
                cx,
            ),
            meta.map(|meta| {
                self.render_selectable_text_scoped(
                    "cloud-sync-list-meta",
                    meta.clone(),
                    meta,
                    theme.text_muted,
                    cx,
                )
            }),
            mono,
            Some(self.mono_font_family.clone()),
        )
    }

    pub(super) fn format_cloud_sync_preview_record(
        &self,
        record: &CloudSyncPreviewRecord,
    ) -> String {
        let Some(key) = cloud_sync_preview_record_label_key(record.action.as_str()) else {
            return record.reason_code.clone();
        };
        self.i18n_replace(
            key,
            &[
                ("name", record.name.clone()),
                (
                    "target",
                    record
                        .target_name
                        .clone()
                        .unwrap_or_else(|| "—".to_string()),
                ),
            ],
        )
    }
}
