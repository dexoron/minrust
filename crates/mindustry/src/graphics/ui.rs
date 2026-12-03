//! Backend-neutral UI tree and layout/hit-testing primitives.

use arc::graphics::Color;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct UiRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl UiRect {
    pub fn contains(self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.width && y < self.y + self.height
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum UiWidget {
    Label {
        text: String,
        bounds: UiRect,
        color: Color,
    },
    Button {
        id: String,
        text: String,
        bounds: UiRect,
        enabled: bool,
    },
    Panel {
        bounds: UiRect,
        color: Color,
        children: Vec<UiWidget>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum UiCommand {
    FillRect {
        bounds: UiRect,
        color: Color,
    },
    Text {
        text: String,
        x: f32,
        y: f32,
        color: Color,
    },
    Button {
        id: String,
        bounds: UiRect,
        text: String,
        enabled: bool,
    },
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiFrame {
    pub commands: Vec<UiCommand>,
}

impl UiFrame {
    pub fn build(root: &UiWidget) -> Self {
        let mut frame = Self::default();
        append_widget(root, &mut frame.commands);
        frame
    }
}

fn append_widget(widget: &UiWidget, commands: &mut Vec<UiCommand>) {
    match widget {
        UiWidget::Label {
            text,
            bounds,
            color,
        } => commands.push(UiCommand::Text {
            text: text.clone(),
            x: bounds.x,
            y: bounds.y,
            color: *color,
        }),
        UiWidget::Button {
            id,
            text,
            bounds,
            enabled,
        } => commands.push(UiCommand::Button {
            id: id.clone(),
            bounds: *bounds,
            text: text.clone(),
            enabled: *enabled,
        }),
        UiWidget::Panel {
            bounds,
            color,
            children,
        } => {
            commands.push(UiCommand::FillRect {
                bounds: *bounds,
                color: *color,
            });
            for child in children {
                append_widget(child, commands);
            }
        }
    }
}

/// Returns the topmost enabled button under the pointer.
pub fn hit_test(widget: &UiWidget, x: f32, y: f32) -> Option<&str> {
    match widget {
        UiWidget::Button {
            id,
            bounds,
            enabled: true,
            ..
        } if bounds.contains(x, y) => Some(id),
        UiWidget::Panel { children, .. } => children
            .iter()
            .rev()
            .find_map(|child| hit_test(child, x, y)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_ui_commands_and_hits_topmost_enabled_button() {
        let root = UiWidget::Panel {
            bounds: UiRect {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 80.0,
            },
            color: Color::DARK_GRAY,
            children: vec![
                UiWidget::Button {
                    id: "first".into(),
                    text: "One".into(),
                    bounds: UiRect {
                        x: 5.0,
                        y: 5.0,
                        width: 40.0,
                        height: 20.0,
                    },
                    enabled: true,
                },
                UiWidget::Button {
                    id: "second".into(),
                    text: "Two".into(),
                    bounds: UiRect {
                        x: 10.0,
                        y: 10.0,
                        width: 40.0,
                        height: 20.0,
                    },
                    enabled: true,
                },
            ],
        };
        let frame = UiFrame::build(&root);
        assert_eq!(frame.commands.len(), 3);
        assert_eq!(hit_test(&root, 15.0, 15.0), Some("second"));
        assert_eq!(hit_test(&root, 90.0, 70.0), None);
    }
}
