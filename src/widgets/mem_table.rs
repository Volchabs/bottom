use std::{borrow::Cow, cmp::max, num::NonZeroU16};

use crate::{
    app::{AppConfigFields, data::InnerData},
    canvas::components::data_table::{
        Column, ColumnHeader, DataTable, DataTableColumn, DataTableProps, DataTableStyling,
        DataToCell,
    },
    collection::memory::MemData,
    get_binary_unit_and_denominator,
    options::config::style::Styles,
};

pub struct MemWidgetData {
    pub name: String,  // "RAM", "SWP", ...
    pub data: MemData, // crate::collection::memory::MemData (used_bytes, total_bytes)
}

pub enum MemWidgetColumn {
    Name,
    Percent,
    Used,
    Total,
}

impl ColumnHeader for MemWidgetColumn {
    fn text(&self) -> Cow<'static, str> {
        match self {
            MemWidgetColumn::Name => "Mem".into(),
            MemWidgetColumn::Percent => "Use%".into(),
            MemWidgetColumn::Used => "Used".into(),
            MemWidgetColumn::Total => "Total".into(),
        }
    }
}

impl MemWidgetData {
    pub fn percent(&self) -> String {
        format!("{:.0}%", self.data.percentage())
    }

    pub fn used(&self) -> String {
        let (unit, denominator) = get_binary_unit_and_denominator(self.data.total_bytes.get());
        format!("{:.1}{}", self.data.used_bytes as f64 / denominator, unit)
    }
    pub fn total(&self) -> String {
        let (unit, denominator) = get_binary_unit_and_denominator(self.data.total_bytes.get());
        format!(
            "{:.1}{}",
            self.data.total_bytes.get() as f64 / denominator,
            unit
        )
    }
}

impl DataToCell<MemWidgetColumn> for MemWidgetData {
    fn to_cell_text(
        &self, column: &MemWidgetColumn, _calculated_width: NonZeroU16,
    ) -> Option<Cow<'static, str>> {
        Some(match column {
            MemWidgetColumn::Name => self.name.clone().into(),
            MemWidgetColumn::Percent => self.percent().into(),
            MemWidgetColumn::Used => self.used().into(),
            MemWidgetColumn::Total => self.total().into(),
        })
    }

    fn column_widths<C: DataTableColumn<MemWidgetColumn>>(
        data: &[MemWidgetData], _columns: &[C],
    ) -> Vec<u16>
    where
        Self: Sized,
    {
        let mut widths = vec![0; 4];

        data.iter().for_each(|row| {
            widths[0] = max(widths[0], row.name.len() as u16);
            widths[1] = max(widths[1], row.percent().len() as u16);
            widths[2] = max(widths[2], row.used().len() as u16);
            widths[3] = max(widths[3], row.total().len() as u16);
        });

        widths
    }
}

pub struct MemTableWidget {
    pub table: DataTable<MemWidgetData, MemWidgetColumn>,
    pub force_update_data: bool,
}

impl MemTableWidget {
    pub fn new(config: &AppConfigFields, palette: &Styles) -> Self {
        let columns = [
            Column::soft(MemWidgetColumn::Name, None),
            Column::soft(MemWidgetColumn::Percent, None),
            Column::soft(MemWidgetColumn::Used, None),
            Column::soft(MemWidgetColumn::Total, None),
        ];

        let props = DataTableProps {
            title: Some(" Memory ".into()),
            table_gap: config.table_gap,
            left_to_right: false,
            is_basic: config.use_basic_mode,
            show_table_scroll_position: config.show_table_scroll_position,
            show_table_scroll_bar: config.show_table_scroll_bar,
            show_current_entry_when_unfocused: false,
        };

        let styling = DataTableStyling::from_palette(palette);

        let table = DataTable::new(columns, props, styling);

        Self {
            table,
            force_update_data: false,
        }
    }
    pub fn force_data_update(&mut self) {
        self.force_update_data = true;
    }
    pub fn set_table_data(&mut self, data: &InnerData) {
        let mut rows = Vec::new();
        if let Some(ram) = &data.ram_harvest {
            rows.push(MemWidgetData {
                name: "RAM".into(),
                data: ram.clone(),
            });
        }
        if let Some(swap) = &data.swap_harvest {
            rows.push(MemWidgetData {
                name: "SWP".into(),
                data: swap.clone(),
            });
        }
        self.table.set_data(rows);
        self.force_update_data = false;
    }
}
