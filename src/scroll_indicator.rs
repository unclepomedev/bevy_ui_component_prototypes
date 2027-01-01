mod components;
mod paint;
mod style;
mod sync;
mod thumb;

pub use self::{
    components::{
        ScrollIndicator, ScrollIndicatorAxis, horizontal_scroll_indicator, scroll_indicator,
    },
    style::{ScrollIndicatorMetrics, ScrollIndicatorStyle},
};

pub(crate) use self::{
    paint::IndicatorPainter,
    sync::ScrollIndicatorStylePlugin,
    thumb::{ThumbSpan, thumb},
};
