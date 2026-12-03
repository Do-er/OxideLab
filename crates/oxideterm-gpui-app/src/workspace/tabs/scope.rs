use super::*;

const fn tab_cleanup_menu_should_open(trigger_hovered: bool, menu_hovered: bool) -> bool {
    trigger_hovered || menu_hovered
}

impl WorkspaceApp {
    pub(in crate::workspace) fn set_tab_cleanup_trigger_hovered(
        &mut self,
        hovered: bool,
        cx: &mut Context<Self>,
    ) {
        if self.main_window_tabs.cleanup_trigger_hovered == hovered {
            return;
        }
        self.main_window_tabs.cleanup_trigger_hovered = hovered;
        self.sync_tab_cleanup_menu_hover_state(cx);
    }

    pub(in crate::workspace) fn set_tab_cleanup_menu_hovered(
        &mut self,
        hovered: bool,
        cx: &mut Context<Self>,
    ) {
        if self.main_window_tabs.cleanup_menu_hovered == hovered {
            return;
        }
        self.main_window_tabs.cleanup_menu_hovered = hovered;
        self.sync_tab_cleanup_menu_hover_state(cx);
    }

    pub(in crate::workspace) fn open_tab_cleanup_menu(&mut self, cx: &mut Context<Self>) {
        self.main_window_tabs.cleanup_trigger_hovered = true;
        if !self.main_window_tabs.cleanup_menu_open {
            self.main_window_tabs.cleanup_menu_open = true;
            cx.notify();
        }
    }

    pub(in crate::workspace) fn close_tab_cleanup_menu(&mut self) -> bool {
        let was_open = self.main_window_tabs.cleanup_menu_open
            || self.main_window_tabs.cleanup_trigger_hovered
            || self.main_window_tabs.cleanup_menu_hovered;
        self.main_window_tabs.cleanup_menu_open = false;
        self.main_window_tabs.cleanup_trigger_hovered = false;
        self.main_window_tabs.cleanup_menu_hovered = false;
        was_open
    }

    fn sync_tab_cleanup_menu_hover_state(&mut self, cx: &mut Context<Self>) {
        let should_open = tab_cleanup_menu_should_open(
            self.main_window_tabs.cleanup_trigger_hovered,
            self.main_window_tabs.cleanup_menu_hovered,
        );
        if self.main_window_tabs.cleanup_menu_open != should_open {
            self.main_window_tabs.cleanup_menu_open = should_open;
        }
        cx.notify();
    }

    pub(in crate::workspace) fn tab_cleanup_label(&self, target: TabCleanupTarget) -> String {
        match target {
            TabCleanupTarget::Global => self.i18n.t("sidebar.tab_scope.global"),
            TabCleanupTarget::LocalTerminal => self.i18n.t("sidebar.tab_scope.local"),
            TabCleanupTarget::All => self.i18n.t("sidebar.tab_scope.all"),
        }
    }

    const fn tab_cleanup_icon(target: TabCleanupTarget) -> LucideIcon {
        match target {
            TabCleanupTarget::Global => LucideIcon::AppWindow,
            TabCleanupTarget::LocalTerminal => LucideIcon::Terminal,
            TabCleanupTarget::All => LucideIcon::Layers,
        }
    }

    fn is_non_terminal_page_tab(tab: &Tab) -> bool {
        !matches!(
            tab.kind,
            TabKind::LocalTerminal
                | TabKind::SshTerminal
                | TabKind::MoshTerminal
                | TabKind::Workspace
        )
    }

    pub(in crate::workspace) fn tab_cleanup_count(
        &self,
        target: TabCleanupTarget,
        cx: &App,
    ) -> usize {
        let host = self.tab_host.read(cx);
        match target {
            TabCleanupTarget::Global => host
                .unfiltered_main_tabs()
                .filter(|(_, tab)| {
                    Self::is_non_terminal_page_tab(tab)
                        || host.tab_contents(tab.id).iter().any(|content| {
                            if let TabContent::Page(page_id) = content {
                                host.tab_by_id(*page_id).is_some_and(Self::is_non_terminal_page_tab)
                            } else {
                                false
                            }
                        })
                })
                .count(),
            TabCleanupTarget::LocalTerminal => host
                .unfiltered_main_tabs()
                .filter(|(_, tab)| {
                    self.tab_affinities(tab.id, cx)
                        .contains(&TabAffinity::LocalTerminal)
                })
                .count(),
            TabCleanupTarget::All => host.unfiltered_main_tabs().count(),
        }
    }

    pub(in crate::workspace) fn cleanup_tabs(
        &mut self,
        target: TabCleanupTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_tab_cleanup_menu();
        self.main_window_tabs.drag = None;

        match target {
            TabCleanupTarget::All => {
                let tab_ids = self
                    .tab_host
                    .read(cx)
                    .unfiltered_main_tabs()
                    .map(|(_, tab)| tab.id)
                    .collect::<Vec<_>>();
                for tab_id in tab_ids {
                    self.force_close_tab_by_id(tab_id, window, cx);
                }
            }
            TabCleanupTarget::Global => {
                let mut page_ids = Vec::new();
                for (_, tab) in self.tab_host.read(cx).unfiltered_main_tabs() {
                    if Self::is_non_terminal_page_tab(tab) {
                        if !page_ids.contains(&tab.id) {
                            page_ids.push(tab.id);
                        }
                    } else {
                        for content in self.tab_host.read(cx).tab_contents(tab.id) {
                            if let TabContent::Page(page_id) = content
                                && let Some(page_tab) = self.tab_by_id(page_id, cx)
                                && Self::is_non_terminal_page_tab(page_tab)
                                && !page_ids.contains(&page_id)
                            {
                                page_ids.push(page_id);
                            }
                        }
                    }
                }
                for page_id in page_ids {
                    self.force_close_tab_by_id(page_id, window, cx);
                }
            }
            TabCleanupTarget::LocalTerminal => {
                let mut full_tabs = Vec::new();
                let mut split_panes = Vec::new();
                for (_, tab) in self.tab_host.read(cx).unfiltered_main_tabs() {
                    let contents = self.tab_host.read(cx).tab_contents(tab.id);
                    if contents.is_empty() {
                        continue;
                    }
                    let all_local = contents.iter().all(|content| {
                        matches!(
                            content,
                            TabContent::Terminal(session_id)
                                if self
                                    .terminal_affinities(*session_id, cx)
                                    .contains(&TabAffinity::LocalTerminal)
                        )
                    });
                    if all_local {
                        full_tabs.push(tab.id);
                    } else if let Some(root) = &tab.root_pane {
                        let mut pane_ids = Vec::new();
                        root.collect_pane_ids(&mut pane_ids);
                        for pane_id in pane_ids {
                            if root.session_id_for_pane(pane_id).is_some_and(|session_id| {
                                self.terminal_affinities(session_id, cx)
                                    .contains(&TabAffinity::LocalTerminal)
                            }) {
                                split_panes.push((tab.id, pane_id));
                            }
                        }
                    }
                }
                for tab_id in full_tabs {
                    self.force_close_tab_by_id(tab_id, window, cx);
                }
                for (tab_id, pane_id) in split_panes {
                    self.force_close_terminal_pane_in_tab(tab_id, pane_id, window, cx);
                }
            }
        }
        cx.notify();
    }

    fn tab_cleanup_trigger_metrics(
        &self,
        window: &Window,
        available_width: f32,
    ) -> (String, f32) {
        let label = self.i18n.t("sidebar.tab_scope.clean_tabs");
        let trigger_text_width =
            self.tab_text_width(&label, self.tokens.metrics.ui_text_sm, window);
        let max_option_text_width = TabCleanupTarget::ALL.iter().fold(0.0f32, |acc, target| {
            let option_label = self.tab_cleanup_label(*target);
            acc.max(self.tab_text_width(&option_label, self.tokens.metrics.ui_text_sm, window))
        });
        let option_extra = 14.0 + self.tokens.spacing.two * 2.0 + 16.0;
        let content_width = trigger_text_width.max(max_option_text_width + option_extra);
        let width = (content_width + self.tokens.metrics.ui_control_padding_x * 3.5)
            .clamp(116.0, 180.0)
            .min(available_width.max(0.0));
        (label, width)
    }

    pub(in crate::workspace) fn render_tab_cleanup_icon_button(
        &self,
        action_button_size: f32,
        text_color: u32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let label = self.i18n.t("sidebar.tab_scope.clean_tabs");
        let menu_open = self.main_window_tabs.cleanup_menu_open;
        let workspace = cx.entity().downgrade();
        let anchor_workspace = cx.entity();
        let button = div()
            .id("titlebar-tab-scope")
            .flex_none()
            .role(gpui::Role::Button)
            .aria_label(label.clone())
            .on_hover(cx.listener(|this, hovered: &bool, _window, cx| {
                this.set_tab_cleanup_trigger_hovered(*hovered, cx);
            }))
            .on_a11y_action(gpui::AccessibleAction::Click, move |_, _window, cx| {
                let _ = workspace.update(cx, |this, cx| {
                    this.open_tab_cleanup_menu(cx);
                });
            })
            .child(
                oxideterm_gpui_ui::button::icon_button(
                    &self.tokens,
                    Self::render_lucide_icon(
                        LucideIcon::Rocket,
                        self.tokens.metrics.sidebar_action_icon_size,
                        rgb(text_color),
                    ),
                    oxideterm_gpui_ui::button::IconButtonOptions {
                        has_background: menu_open,
                        background: menu_open.then(|| rgb(self.tokens.ui.bg_hover).into()),
                        ..oxideterm_gpui_ui::button::IconButtonOptions::opaque_toolbar(
                            action_button_size,
                            oxideterm_gpui_ui::button::ButtonRadius::Md,
                        )
                    },
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _window, cx| {
                        this.open_tab_cleanup_menu(cx);
                        cx.stop_propagation();
                    }),
                ),
            );
        // The menu is root-mounted, so it can only be placed correctly once the
        // trigger reports its bounds; the probe keeps that rect current.
        oxideterm_gpui_ui::select::select_anchor_probe(
            SelectAnchorId::TitlebarTabCleanup,
            button,
            move |anchor, window, cx| {
                window.defer(cx, move |_, cx| {
                    let _ =
                        anchor_workspace.update(cx, |this, cx| this.update_select_anchor(anchor, cx));
                })
            },
        )
        .into_any_element()
    }

    pub(in crate::workspace) fn render_tab_cleanup_menu(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.main_window_tabs.cleanup_menu_open || !self.window_titlebar_visible(window) {
            self.close_tab_cleanup_menu();
            return None;
        }
        let anchor = self.select_anchors.get(&SelectAnchorId::TitlebarTabCleanup)?;
        let viewport_width = f32::from(window.viewport_size().width);
        let (_, menu_width) = self.tab_cleanup_trigger_metrics(window, viewport_width);
        // Center the menu directly beneath the trigger button while keeping it inside the window.
        let trigger_center =
            f32::from(anchor.bounds.origin.x) + f32::from(anchor.bounds.size.width) * 0.5;
        let left = (trigger_center - menu_width * 0.5)
            .clamp(8.0, (viewport_width - menu_width - 8.0).max(8.0));
        let top = (f32::from(anchor.bounds.origin.y) + f32::from(anchor.bounds.size.height) - 2.0)
            .max(0.0);

        let mut popup = oxideterm_gpui_ui::select::select_overlay_popup(&self.tokens, menu_width)
            .pt(px(2.0))
            .pb(px(self.tokens.spacing.one))
            .px(px(self.tokens.spacing.one))
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                div()
                    .w_full()
                    .px(px(self.tokens.spacing.two))
                    .pt(px(1.0))
                    .pb(px(3.0))
                    .mb(px(1.0))
                    .border_b_1()
                    .border_color(self.workspace_divider_color(self.tokens.ui.border, 0x80))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_align(gpui::TextAlign::Center)
                    .text_size(px(10.5))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(rgb(self.tokens.ui.text_muted))
                    .child(self.i18n.t("sidebar.tab_scope.clean_tabs")),
            );
        let hover_bg = rgb(self.tokens.ui.bg_hover);
        let badge_bg = rgb(self.tokens.ui.bg_sunken);
        for target in TabCleanupTarget::ALL {
            if matches!(target, TabCleanupTarget::All) {
                popup = popup.child(
                    div()
                        .w_full()
                        .h(px(1.0))
                        .my(px(2.0))
                        .bg(self.workspace_divider_color(self.tokens.ui.border, 0x80)),
                );
            }
            let label = self.tab_cleanup_label(target);
            let count = self.tab_cleanup_count(target, cx);
            let enabled = count > 0;
            let destructive = matches!(target, TabCleanupTarget::All) && enabled;
            let icon = Self::tab_cleanup_icon(target);
            let workspace = cx.entity().downgrade();
            let text_color = if destructive {
                rgb(self.tokens.ui.error)
            } else {
                rgb(self.tokens.ui.text)
            };
            let icon_color = if destructive {
                rgb(self.tokens.ui.error)
            } else {
                rgb(self.tokens.ui.text_muted)
            };
            let mut row = div()
                .id(("titlebar-tab-cleanup-option", target as usize))
                .w_full()
                .h(px(28.0))
                .px(px(self.tokens.spacing.two))
                .rounded(px(self.tokens.radii.sm))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(self.tokens.spacing.two))
                .text_size(px(self.tokens.metrics.ui_text_sm))
                .text_color(text_color)
                .opacity(if enabled { 1.0 } else { 0.45 })
                .role(gpui::Role::MenuItem)
                .aria_label(label.clone())
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex()
                        .items_center()
                        .gap(px(self.tokens.spacing.two))
                        .child(Self::render_lucide_icon(icon, 14.0, icon_color))
                        .child(div().flex_1().min_w(px(0.0)).truncate().child(label)),
                )
                .child(
                    div()
                        .flex_none()
                        .min_w(px(20.0))
                        .h(px(18.0))
                        .px(px(6.0))
                        .rounded_full()
                        .bg(badge_bg)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(self.tokens.metrics.ui_text_xs))
                        .text_color(if destructive {
                            rgb(self.tokens.ui.error)
                        } else {
                            rgb(self.tokens.ui.text_muted)
                        })
                        .child(count.to_string()),
                );

            if enabled {
                row = row
                    .cursor_pointer()
                    .hover(move |item| item.bg(hover_bg))
                    .on_a11y_action(gpui::AccessibleAction::Click, move |_, window, cx| {
                        let _ = workspace.update(cx, |this, cx| {
                            this.cleanup_tabs(target, window, cx);
                        });
                    })
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| {
                            this.cleanup_tabs(target, window, cx);
                            cx.stop_propagation();
                        }),
                    );
            } else {
                row = row.cursor_default();
            }

            popup = popup.child(row);
        }

        let panel = oxideterm_gpui_ui::select::select_event_boundary(div().w_full().child(popup));

        Some(
            div()
                .id("titlebar-tab-cleanup-menu")
                .absolute()
                .left(px(left))
                .top(px(top))
                .w(px(menu_width))
                .pt(px(4.0))
                .on_hover(cx.listener(|this, hovered: &bool, _window, cx| {
                    this.set_tab_cleanup_menu_hovered(*hovered, cx);
                }))
                .child(panel)
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_cleanup_targets_keep_global_first_and_close_when_leaving_both_regions() {
        assert_eq!(
            TabCleanupTarget::ALL,
            [
                TabCleanupTarget::Global,
                TabCleanupTarget::LocalTerminal,
                TabCleanupTarget::All,
            ]
        );
        assert!(tab_cleanup_menu_should_open(true, false));
        assert!(tab_cleanup_menu_should_open(false, true));
        assert!(tab_cleanup_menu_should_open(true, true));
        assert!(!tab_cleanup_menu_should_open(false, false));
    }
}
