use super::{Game, Screen};
use horizon_client::{text::Text, ui};
use horizon_client_render::hud::HudBatch;
use winit::event::MouseButton;

const TABS: [&str; 5] = ["Visual", "Capes", "Optimizer", "Emotes", "Settings"];
const PANEL_MAX_WIDTH: f32 = 760.0;
const PANEL_MAX_HEIGHT: f32 = 500.0;
const NAV_WIDTH: f32 = 174.0;
const NAV_TOP: f32 = 104.0;
const NAV_ROW_HEIGHT: f32 = 42.0;

struct Layout {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

impl Layout {
    fn new(width: f32, height: f32) -> Self {
        let panel_width = width.min(PANEL_MAX_WIDTH);
        let panel_height = height.min(PANEL_MAX_HEIGHT);
        Self {
            x: ((width - panel_width) / 2.0).floor(),
            y: ((height - panel_height) / 2.0).floor(),
            width: panel_width,
            height: panel_height,
        }
    }
}

impl Game<'_> {
    pub(super) fn draw_moonlit_menu(&mut self, batch: &mut HudBatch) {
        let atlas = &self.gui.atlas;
        ui::menu_background(batch, atlas, 0.0, 0.0, batch.width, batch.height, true);
        batch.fill(atlas, 0.0, 0.0, batch.width, batch.height, 0x99060210);

        let layout = Layout::new(batch.width, batch.height);
        let right = layout.x + layout.width;
        let bottom = layout.y + layout.height;
        let content_x = layout.x + NAV_WIDTH + 28.0;
        let content_width = right - content_x - 24.0;

        batch.fill(
            atlas,
            layout.x,
            layout.y,
            layout.width,
            layout.height,
            0xF20E0B18,
        );
        batch.fill(atlas, layout.x, layout.y, layout.width, 1.0, 0xFF62448F);
        batch.fill(atlas, layout.x, bottom - 1.0, layout.width, 1.0, 0xFF302443);
        batch.fill(atlas, layout.x, layout.y, 1.0, layout.height, 0xFF302443);
        batch.fill(atlas, right - 1.0, layout.y, 1.0, layout.height, 0xFF302443);

        batch.fill(
            atlas,
            layout.x + NAV_WIDTH,
            layout.y,
            1.0,
            layout.height,
            0xFF302443,
        );
        batch.text(
            atlas,
            "MOONLIT CLIENT",
            layout.x + 22.0,
            layout.y + 22.0,
            0xFFF1E9FF,
            true,
        );
        batch.text(
            atlas,
            "IN-GAME MENU",
            layout.x + 22.0,
            layout.y + 40.0,
            0xFF9C8AB9,
            true,
        );

        let close_x = right - 46.0;
        let close_y = layout.y + 16.0;
        let close_hover = ui::hovered(self.cursor, close_x, close_y, 28.0, 24.0);
        ui::button(
            batch,
            atlas,
            close_x,
            close_y,
            28.0,
            24.0,
            &Text::literal("X"),
            true,
            close_hover,
        );

        for (index, tab) in TABS.iter().enumerate() {
            let tab_y = layout.y + NAV_TOP + index as f32 * NAV_ROW_HEIGHT;
            let selected = self.moonlit_menu_tab == index;
            let hovered = ui::hovered(self.cursor, layout.x + 12.0, tab_y, NAV_WIDTH - 24.0, 34.0);
            if selected || hovered {
                batch.fill(
                    atlas,
                    layout.x + 12.0,
                    tab_y,
                    NAV_WIDTH - 24.0,
                    34.0,
                    if selected { 0xFF281C42 } else { 0xFF1B1628 },
                );
            }
            if selected {
                batch.fill(atlas, layout.x + 12.0, tab_y + 5.0, 2.0, 24.0, 0xFFB18AFF);
            }
            batch.text(
                atlas,
                tab,
                layout.x + 28.0,
                tab_y + 12.0,
                if selected { 0xFFE8D9FF } else { 0xFFB7ADC9 },
                true,
            );
        }

        let selected = self.moonlit_menu_tab.min(TABS.len() - 1);
        let title = TABS[selected];
        batch.text(atlas, title, content_x, layout.y + 29.0, 0xFFF4EDFF, true);
        batch.text(
            atlas,
            "Moonlit Client features",
            content_x,
            layout.y + 49.0,
            0xFF9C8AB9,
            true,
        );
        batch.fill(
            atlas,
            content_x,
            layout.y + 78.0,
            content_width,
            1.0,
            0xFF302443,
        );

        let card_y = layout.y + 106.0;
        let card_height = (layout.height - 174.0).max(72.0);
        batch.fill(
            atlas,
            content_x,
            card_y,
            content_width,
            card_height,
            0xFF171222,
        );
        batch.fill(atlas, content_x, card_y, 2.0, card_height, 0xFF8F68D8);
        batch.text(
            atlas,
            "COMING SOON",
            content_x + 22.0,
            card_y + 24.0,
            0xFFB79AFF,
            true,
        );
        batch.text(
            atlas,
            "This is the new in-game menu shell.",
            content_x + 22.0,
            card_y + 55.0,
            0xFFE7E0F3,
            true,
        );
        batch.text(
            atlas,
            "Controls for this tab are not wired up yet.",
            content_x + 22.0,
            card_y + 75.0,
            0xFFAAA0BC,
            true,
        );

        batch.text(
            atlas,
            "K OR ESC TO CLOSE",
            content_x,
            bottom - 28.0,
            0xFF9C8AB9,
            true,
        );
    }

    pub(super) fn moonlit_menu_click(&mut self, button: MouseButton) {
        if button != MouseButton::Left {
            return;
        }
        let (width, height) = self.gui_size();
        let layout = Layout::new(width, height);
        let close_x = layout.x + layout.width - 46.0;
        let close_y = layout.y + 16.0;
        if ui::hovered(self.cursor, close_x, close_y, 28.0, 24.0) {
            self.close_moonlit_menu();
            return;
        }
        let nav_x = layout.x + 12.0;
        for index in 0..TABS.len() {
            let y = layout.y + NAV_TOP + index as f32 * NAV_ROW_HEIGHT;
            if ui::hovered(self.cursor, nav_x, y, NAV_WIDTH - 24.0, 34.0) {
                self.moonlit_menu_tab = index;
                self.audio.play_button_click();
                return;
            }
        }
    }

    pub(super) fn close_moonlit_menu(&mut self) {
        if self.screen == Screen::MoonlitMenu {
            self.screen = Screen::Playing;
            self.capture(true);
        }
    }
}
