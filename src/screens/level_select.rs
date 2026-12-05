use std::{fs, path::Path};

use imgui_app::dear_imgui_rs::{ChildFlags, Key, StyleColor, StyleVar, Ui};

use crate::{SharedState, Task, widgets::{error_display, filtered_list_box}};

pub struct State {
    pub error: Option<anyhow::Error>,
    pub levels: Vec<LevelListItem>,
    pub filtered_indices: Vec<usize>,
    pub filter: String,
    pub selected_level_index: Option<usize>,
    pub get_focus: bool
}

impl State {
    pub fn new(worlds: &Path) -> Self {
        let (levels, error) = match list_levels(worlds) {
            Ok(levels) => (levels, None),
            Err(err) => (Vec::new(), Some(err)),
        };
        let filtered_indices: Vec<_> = Vec::from_iter(0..levels.len());
        
        Self {
            error,
            levels,
            filtered_indices,
            filter: String::new(),
            selected_level_index: Some(0),
            get_focus: true
        }
    }
}

#[derive(Debug)]
pub struct LevelListItem {
    name: String,
    search_name: String,
}

impl AsRef<str> for LevelListItem {
    fn as_ref(&self) -> &str {
        self.name.as_str()
    }
}

pub fn build_ui(shared: &mut SharedState, state: &mut State, ui: &Ui) -> Task {
    let _token = ui.push_style_var(StyleVar::WindowPadding([8.0, 8.0]));
    ui.child_window("LevelSelect")
        .size([-1.0, -1.0])
        .child_flags(ChildFlags::ALWAYS_USE_WINDOW_PADDING)
        .build(ui, || build_ui_inner(shared, state, ui))
        .unwrap_or_default()
}

fn build_ui_inner(shared: &mut SharedState, state: &mut State, ui: &Ui) -> Task {
    if let Some(err) = state.error.as_ref() {
        ui.text(format!("An error occurred while listing levels:"));
        error_display(ui, err);
        return Task::None;
    }
    
    let mut open_level = false;
    
    if ui.is_key_pressed(Key::Slash) {
        state.get_focus = true;
    }
    
    {
        let inner_spacing_x = unsafe { ui.style().item_inner_spacing()[0] };
        let button_width = (ui.content_region_avail_width() * (1.0 / 6.0)).round();
        let input_width = ui.content_region_avail_width() - button_width - inner_spacing_x;
        
        let mut hint_color = ui.style_color(StyleColor::Text);
        hint_color[3] *= 0.25;
        let _token = ui.push_style_color(StyleColor::TextDisabled, hint_color);
        
        if state.get_focus {
            ui.set_keyboard_focus_here();
            state.get_focus = false;
        }
        
        ui.set_next_item_width(input_width);
        if ui.input_text("##Level filter", &mut state.filter)
            .hint("Filter levels")
            .build()
        {
            state.filtered_indices = filter_levels(&state.levels, &state.filter.to_lowercase());
            
            // If there's no selection, select the first level in the list
            let is_selection_lost = match &state.selected_level_index {
                Some(current_index) => !state.filtered_indices.contains(current_index),
                None => true
            };
            if is_selection_lost {
                state.selected_level_index = state.filtered_indices.first().cloned();
            }
        }

        ui.same_line_with_spacing(0.0, inner_spacing_x);
        open_level |= ui.button_with_size("Open", [button_width, 0.0]);
    }
    
    open_level |= filtered_list_box(ui,
        "##Level list",
        &mut state.selected_level_index,
        &state.levels,
        &state.filtered_indices,
        [-1.0, -1.0]);
    
    if open_level
        && let Some(index) = state.selected_level_index
    {
        let level = &state.levels[index];
        let path = shared.worlds_path.join(&level.name);
        return Task::OpenLevel(path);
    }
    
    Task::None
}

fn list_levels(path: &Path) -> anyhow::Result<Vec<LevelListItem>> {
    let mut levels = Vec::new();
    
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        
        let level_path = entry.path();
        let level_name = entry.file_name().to_string_lossy().into_owned();
        
        let map_path = level_path.join("Map.bin");
        let ini_path = level_path.join("World.ini");
        if !fs::exists(&map_path)? || !fs::exists(&ini_path)? {
            continue;
        }
        
        let level = LevelListItem {
            search_name: level_name.to_lowercase(),
            name: level_name,
        };
        levels.push(level);
    }
    
    Ok(levels)
}

fn filter_levels(levels: &[LevelListItem], filter: &str) -> Vec<usize> {
    levels.iter()
        .enumerate()
        .filter(|(_, level)| level.search_name.contains(filter))
        .map(|(i, _)| i)
        .collect()
}
