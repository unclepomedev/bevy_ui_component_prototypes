use bevy::{prelude::*, ui::widget::ImageNodeSize};

/// How the images of the items fit the space inside their cells.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageFit {
    /// As large as fits without changing the proportions.
    #[default]
    Contain,
    Stretch,
    /// Like `Contain`, but never larger than the image itself, in logical pixels.
    Original,
}

/// Not a [`ButtonIcon`](crate::button::ButtonIcon): that one is made a square in the color of the text.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct GridImage {
    pub(crate) fit: ImageFit,
    /// The color the app gave the image, before the tint of the cell.
    pub(crate) color: Color,
}

/// The parent of a [`GridImage`], which limits the image to its own size for `ImageFit::Original`. The layout cannot
/// do both on one node: a second maximum breaks the ratio.
#[derive(Component, Clone, Copy, Default)]
pub(crate) struct GridImageBox;

pub(crate) fn box_node(fit: ImageFit, size: Option<Vec2>) -> Node {
    let (width, height) = match (fit, size) {
        (ImageFit::Original, Some(size)) => (px(size.x), px(size.y)),
        _ => (percent(100), percent(100)),
    };
    Node {
        width,
        height,
        max_width: percent(100),
        max_height: percent(100),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

/// `size` is `None` while the image is loading.
///
/// No `NodeImageMode` keeps the proportions within a box, so the layout does: the image takes the width, and
/// `max_height` makes it narrower. Do not add a `max_width`, which breaks the ratio.
pub(crate) fn image_node(fit: ImageFit, size: Option<Vec2>) -> Node {
    match fit {
        ImageFit::Contain | ImageFit::Original => Node {
            width: percent(100),
            max_height: percent(100),
            aspect_ratio: size.map(|size| size.x / size.y),
            ..default()
        },
        ImageFit::Stretch => Node {
            width: percent(100),
            height: percent(100),
            ..default()
        },
    }
}

type SizedImages<'w, 's> = Query<
    'w,
    's,
    (
        &'static GridImage,
        &'static ImageNodeSize,
        &'static ChildOf,
        &'static mut Node,
    ),
    Or<(Added<GridImage>, Changed<ImageNodeSize>)>,
>;

pub(super) fn fit_images(
    mut images: SizedImages,
    mut boxes: Query<&mut Node, (With<GridImageBox>, Without<GridImage>)>,
) {
    for (image, size, parent, mut node) in &mut images {
        let size = size.size().as_vec2();
        let size = (size.x > 0.0 && size.y > 0.0).then_some(size);
        node.set_if_neq(image_node(image.fit, size));
        if let Ok(mut around) = boxes.get_mut(parent.parent()) {
            around.set_if_neq(box_node(image.fit, size));
        }
    }
}
