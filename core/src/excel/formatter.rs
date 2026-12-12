use super::{operations::TableTheme, profiler::letter};
use umya_spreadsheet::{
    OrientationValues, Pane, PaneStateValues, PaneValues, SheetView, Worksheet,
};
#[allow(clippy::too_many_arguments)] // layout options map 1:1 to StyleAndLayoutTable fields
pub fn layout(
    s: &mut Worksheet,
    head: u32,
    end: u32,
    theme: &TableTheme,
    fit: bool,
    freeze: bool,
    filter: bool,
    landscape: bool,
) {
    let w = s.get_highest_column();
    for c in 1..=w {
        let style = s.get_cell_mut((c, head)).get_style_mut();
        style.set_background_color(match theme {
            TableTheme::Blue => "FF254F79",
            TableTheme::Green => "FF276750",
            TableTheme::Slate => "FF334155",
        });
        style
            .get_font_mut()
            .set_bold(true)
            .get_color_mut()
            .set_argb("FFFFFFFF");
        if fit {
            let width = (head..=end)
                .map(|r| s.get_formatted_value((c, r)).chars().count())
                .max()
                .unwrap_or(0);
            s.get_column_dimension_by_number_mut(&c)
                .set_width((width + 2).clamp(8, 80) as f64);
        }
    }
    if filter && w > 0 {
        s.set_auto_filter(format!("A{head}:{}{end}", letter(w)))
    }
    if freeze {
        let mut pane = Pane::default();
        pane.set_vertical_split(head as f64)
            .set_state(PaneStateValues::Frozen)
            .set_active_pane(PaneValues::BottomLeft);
        pane.get_top_left_cell_mut()
            .set_coordinate(format!("A{}", head + 1));
        let views = s.get_sheet_views_mut().get_sheet_view_list_mut();
        if views.is_empty() {
            views.push(SheetView::default())
        }
        views[0].set_pane(pane);
    }
    if landscape {
        s.get_page_setup_mut()
            .set_orientation(OrientationValues::Landscape)
            .set_fit_to_width(1)
            .set_fit_to_height(0);
    }
}
