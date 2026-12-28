use freya::prelude::*;
use freya::query::MutationStateData;
use freya::router::RouterContext;
use solace_auth::MinecraftAccount;

use crate::components::{Avatar, Button, Icon, IconType, TextInput, use_microsoft_login};
use crate::hooks::{
    AddOfflineAccountKeys, try_default_account, use_add_offline_account, use_current_account,
};
use crate::i18n::t;
use crate::routes::Route;
use crate::theme::{colors, rounded, text_size};
use crate::ui::border_all_color;
use crate::view::onboarding::{
    onboarding_illustration, onboarding_nav, onboarding_page, step_heading,
};

#[derive(PartialEq)]
pub struct OnboardingAccount;

impl Component for OnboardingAccount {
    fn render(&self) -> impl IntoElement {
        let account_query = use_current_account();
        let msa = use_microsoft_login();

        let account = try_default_account(&account_query);
        let has_account = account.is_some();

        let content = rect()
            .vertical()
            .width(Size::fill())
            .spacing(24.)
            .child(step_heading(
                t("solace.onboarding.account.title"),
                t("solace.onboarding.account.subtitle"),
            ))
            .child(match &account {
                Some(account) => account_preview(account).into_element(),
                None => {
                    let start = msa.clone();
                    rect()
                        .vertical()
                        .spacing(12.)
                        .child(sign_in_card(msa.pending, msa.error.clone(), move |_| {
                            start.start()
                        }))
                        .child(OnboardingOfflineAccount)
                        .child(
                            Button::new()
                                .secondary()
                                .on_press(|_| {
                                    let _ = RouterContext::get()
                                        .replace(Route::OnboardingBundlePicker {});
                                })
                                .text(t("solace.onboarding.account.skip")),
                        )
                        .into_element()
                }
            })
            .into_element();

        let page = onboarding_page(
            onboarding_illustration(IconType::OnboardingAccount),
            content,
            onboarding_nav(
                Some(Route::OnboardingLanguage {}),
                Route::OnboardingBundlePicker {},
                has_account,
            ),
        );

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .child(page)
            .maybe_child(msa.popup())
    }
}

/// Offline profiles are local names, so they do not depend on a Microsoft
/// account or an internet connection. Microsoft sign-in stays available above
/// for online play and the official account-backed features.
#[derive(PartialEq)]
struct OnboardingOfflineAccount;

impl Component for OnboardingOfflineAccount {
    fn render(&self) -> impl IntoElement {
        let mut username = use_state(String::new);
        let mut open = use_state(|| false);
        let add_offline = use_add_offline_account();
        let error = match &*add_offline.read().state() {
            MutationStateData::Settled {
                res: Err(err), ..
            }
            | MutationStateData::Loading {
                res: Some(Err(err)), ..
            } => Some(err.to_string()),
            _ => None,
        };
        let submit = move |_| {
            let name = username.peek().trim().to_string();
            if !name.is_empty() {
                add_offline.mutate(AddOfflineAccountKeys { username: name });
            }
        };
        if !*open.read() {
            return Button::new()
                .secondary()
                .on_press(move |_| open.set(true))
                .child(Icon::new(IconType::Users01).size(16.))
                .text(t("solace.onboarding.account.offline_open"))
                .into_element();
        }

        let can_submit = !username.read().trim().is_empty();
        rect()
            .vertical()
            .width(Size::fill())
            .spacing(10.)
            .padding(Gaps::new_all(16.))
            .corner_radius(rounded(12.))
            .background(colors::component_bg())
            .border(border_all_color(1., colors::component_border()))
            .child(
                label()
                    .text(t("solace.onboarding.account.offline_title"))
                    .font_size(text_size(18.))
                    .font_weight(FontWeight::SEMI_BOLD)
                    .color(colors::fg_primary()),
            )
            .child(
                label()
                    .text(t("solace.onboarding.account.offline_hint"))
                    .font_size(text_size(12.))
                    .color(colors::fg_secondary()),
            )
            .child(
                TextInput::new(username)
                    .placeholder(t("solace.onboarding.account.offline_placeholder"))
                    .width(Size::fill()),
            )
            .maybe_child(error.map(|message| {
                label()
                    .text(message)
                    .font_size(text_size(12.))
                    .color(colors::danger())
                    .into_element()
            }))
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .main_align(Alignment::End)
                    .spacing(8.)
                    .child(
                        Button::new()
                            .ghost()
                            .on_press(move |_| {
                                open.set(false);
                                username.set(String::new());
                            })
                            .text(t("solace.common.cancel")),
                    )
                    .child(
                        Button::new()
                            .primary()
                            .enabled(can_submit)
                            .on_press(submit)
                            .text(t("solace.onboarding.account.offline_submit")),
                    ),
            )
            .into_element()
    }
}

fn account_preview(account: &MinecraftAccount) -> impl IntoElement {
    rect()
        .horizontal()
        .width(Size::fill())
        .spacing(24.)
        .child(
            rect()
                .horizontal()
                .spacing(12.)
                .cross_align(Alignment::Center)
                .child(
                    Avatar::new(account.id.to_string())
                        .width(Size::px(48.))
                        .height(Size::px(48.)),
                )
                .child(
                    rect()
                        .vertical()
                        .spacing(4.)
                        .child(
                            label()
                                .text(account.username.clone())
                                .font_size(text_size(16.))
                                .font_weight(FontWeight::SEMI_BOLD)
                                .color(colors::fg_primary()),
                        )
                        .child(
                            label()
                                .text(account.id.to_string())
                                .font_size(text_size(12.))
                                .color(colors::fg_secondary()),
                        ),
                ),
        )
        .into_element()
}

fn sign_in_card(
    pending: bool,
    error: Option<String>,
    on_add: impl FnMut(Event<PressEventData>) + 'static,
) -> impl IntoElement {
    rect()
        .vertical()
        .spacing(12.)
        .cross_align(Alignment::Start)
        .child(
            Button::new()
                .primary()
                .large()
                .enabled(!pending)
                .on_press(on_add)
                .child(Icon::new(IconType::Globe01).size(16.))
                .text(if pending {
                    t("solace.onboarding.account.signing_in")
                } else {
                    t("solace.onboarding.account.add")
                }),
        )
        .maybe_child(error.map(|message| {
            rect()
                .horizontal()
                .cross_align(Alignment::Center)
                .spacing(6.)
                .child(
                    Icon::new(IconType::AlertTriangle)
                        .size(13.)
                        .color(colors::danger()),
                )
                .child(
                    label()
                        .text(message)
                        .font_size(text_size(12.))
                        .color(colors::danger()),
                )
                .into_element()
        }))
        .into_element()
}
