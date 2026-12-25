use std::collections::BTreeMap;
use std::path::PathBuf;

use freya::prelude::*;

use crate::components::{Button, ButtonVariant, LocalImage, ScrollArea};
use crate::i18n::t;
use crate::shop_catalog::{self, ShopCatalog, ShopCategory, ShopItem};
use crate::theme::{colors, rounded, text_size};

#[derive(Clone, PartialEq)]
struct ShopPageState {
    catalog: Option<ShopCatalog>,
    equipped: BTreeMap<ShopCategory, String>,
    selected: ShopCategory,
    config_dir: Option<PathBuf>,
    error: Option<String>,
}

impl ShopPageState {
    fn load() -> Self {
        let config_dir = oneclient_common::paths::config_dir()
            .map(PathBuf::from)
            .map_err(|err| err.to_string());
        let mut state = Self {
            catalog: None,
            equipped: BTreeMap::new(),
            selected: ShopCategory::Cape,
            config_dir: config_dir.as_ref().ok().cloned(),
            error: None,
        };
        let config_dir = match config_dir {
            Ok(dir) => dir,
            Err(err) => {
                state.error = Some(err);
                return state;
            }
        };

        match ShopCatalog::load(&config_dir.join("shop_catalog.json")) {
            Ok(catalog) => state.catalog = Some(catalog),
            Err(err) => state.error = Some(err.to_string()),
        }
        match shop_catalog::load_equipped(&config_dir.join(shop_catalog::EQUIPPED_FILE)) {
            Ok(equipped) => state.equipped = equipped,
            Err(err) => state.error = Some(err.to_string()),
        }
        state
    }
}

#[derive(PartialEq)]
pub struct LocalShop;

impl Component for LocalShop {
    fn render(&self) -> impl IntoElement {
        let mut state = use_state(ShopPageState::load);
        let snapshot = state.read().clone();
        let categories = [
            (ShopCategory::Cape, "oneclient.shop.category.capes"),
            (ShopCategory::Wings, "oneclient.shop.category.wings"),
            (ShopCategory::Hat, "oneclient.shop.category.hats"),
            (ShopCategory::Badge, "oneclient.shop.category.badges"),
            (ShopCategory::Theme, "oneclient.shop.category.themes"),
        ];

        let controls = categories.into_iter().map(|(category, key)| {
            let active = category == snapshot.selected;
            Button::new()
                .variant(if active {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                })
                .text(t(key))
                .on_press(move |_| {
                    let mut next = state.read().clone();
                    next.selected = category;
                    state.set(next);
                })
                .into_element()
        });

        let cards = snapshot
            .catalog
            .as_ref()
            .map(|catalog| {
                catalog
                    .items
                    .iter()
                    .filter(|item| item.category == snapshot.selected)
                    .map(|item| item_card(item, &snapshot, state))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();

        rect()
            .vertical()
            .width(Size::fill())
            .height(Size::fill())
            .padding(Gaps::new_all(24.))
            .spacing(16.)
            .child(
                rect()
                    .vertical()
                    .spacing(6.)
                    .child(
                        label()
                            .text(t("oneclient.shop.title"))
                            .font_size(text_size(28.))
                            .font_weight(FontWeight::BOLD)
                            .color(colors::fg_primary()),
                    )
                    .child(
                        label()
                            .text(t("oneclient.shop.description"))
                            .font_size(text_size(14.))
                            .color(colors::fg_secondary()),
                    ),
            )
            .children(controls)
            .maybe_child(snapshot.error.as_ref().map(|error| {
                label()
                    .text(format!("{}: {error}", t("oneclient.shop.error")))
                    .font_size(text_size(13.))
                    .color(colors::fg_secondary())
                    .into_element()
            }))
            .child(
                ScrollArea::new()
                    .width(Size::fill())
                    .height(Size::fill())
                    .show_scrollbar(true)
                    .spacing(12.)
                    .children(cards),
            )
    }
}

fn item_card(
    item: &ShopItem,
    state_snapshot: &ShopPageState,
    mut state: State<ShopPageState>,
) -> Element {
    let equipped = state_snapshot.equipped.get(&item.category) == Some(&item.id);
    let category = item.category;
    let id = item.id.clone();
    let config_dir = state_snapshot.config_dir.clone();
    let item_name = item.name.clone();
    let preview = config_dir
        .as_ref()
        .filter(|_| !item.asset.starts_with("placeholder:"))
        .filter(|directory| directory.join(&item.asset).is_file())
        .filter(|_| {
            PathBuf::from(&item.asset)
                .extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| {
                    matches!(
                        extension.to_ascii_lowercase().as_str(),
                        "png" | "jpg" | "jpeg" | "webp"
                    )
                })
        })
        .map(|directory| LocalImage::new(directory.join(&item.asset), 128, true).into_element())
        .unwrap_or_else(|| {
            label()
                .text(t(category_translation_key(category)))
                .font_size(text_size(13.))
                .font_weight(FontWeight::BOLD)
                .color(colors::on_brand())
                .into_element()
        });

    rect()
        .horizontal()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .spacing(16.)
        .padding(Gaps::new_all(16.))
        .corner_radius(rounded(14.))
        .background(colors::page_elevated())
        .child(
            rect()
                .vertical()
                .width(Size::px(104.))
                .height(Size::px(104.))
                .main_align(Alignment::Center)
                .cross_align(Alignment::Center)
                .corner_radius(rounded(12.))
                .background(colors::brand())
                .child(preview),
        )
        .child(
            rect()
                .vertical()
                .width(Size::flex(1.))
                .spacing(5.)
                .child(
                    label()
                        .text(item.name.clone())
                        .font_size(text_size(17.))
                        .font_weight(FontWeight::SEMI_BOLD)
                        .color(colors::fg_primary()),
                )
                .child(
                    label()
                        .text(item.description.clone())
                        .font_size(text_size(13.))
                        .color(colors::fg_secondary()),
                )
                .child(
                    label()
                        .text(t("oneclient.shop.free"))
                        .font_size(text_size(12.))
                        .font_weight(FontWeight::BOLD)
                        .color(colors::brand()),
                ),
        )
        .child(
            Button::new()
                .variant(if equipped {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Primary
                })
                .disabled(equipped)
                .text(if equipped {
                    t("oneclient.shop.equipped")
                } else {
                    t("oneclient.shop.equip")
                })
                .on_press(move |_| {
                    let Some(config_dir) = &config_dir else {
                        let mut next = state.read().clone();
                        next.error = Some(t("oneclient.shop.config_unavailable").to_string());
                        state.set(next);
                        return;
                    };
                    let mut next = state.read().clone();
                    next.equipped.insert(category, id.clone());
                    match shop_catalog::save_equipped(
                        &config_dir.join(shop_catalog::EQUIPPED_FILE),
                        &next.equipped,
                    ) {
                        Ok(()) => next.error = None,
                        Err(err) => {
                            tracing::error!(item = %item_name, %err, "could not save equipped shop item");
                            next.error = Some(err.to_string());
                        }
                    }
                    state.set(next);
                }),
        )
        .into_element()
}

fn category_translation_key(category: ShopCategory) -> &'static str {
    match category {
        ShopCategory::Cape => "oneclient.shop.category.capes",
        ShopCategory::Wings => "oneclient.shop.category.wings",
        ShopCategory::Hat => "oneclient.shop.category.hats",
        ShopCategory::Badge => "oneclient.shop.category.badges",
        ShopCategory::Theme => "oneclient.shop.category.themes",
    }
}
