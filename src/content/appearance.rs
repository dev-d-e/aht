use super::*;
use derive_more::Debug;
use skia_safe::{Image, RRect};

#[derive(Debug)]
pub(crate) enum Appearance {
    Rectangle(Rectangle),
    RoundRectangle(RoundRectangle),
    RectangleCurve(RectangleCurve),
    RoundRectCurve(RoundRectCurve),
    Image(ImageHolder),
}

impl Default for Appearance {
    fn default() -> Self {
        Self::Rectangle(Default::default())
    }
}

impl Appearance {
    pub(crate) fn draw(&mut self, rect: &FixedRect, dcx: &mut DrawCtx) {
        match self {
            Self::Rectangle(o) => o.draw(rect, dcx),
            Self::RoundRectangle(o) => o.draw(rect, dcx),
            Self::RectangleCurve(o) => o.draw(rect, dcx),
            Self::RoundRectCurve(o) => o.draw(rect, dcx),
            Self::Image(o) => o.draw(rect, dcx),
        }
    }

    pub(crate) fn within(&self, rect: &FixedRect, c: &Coord2D) -> bool {
        match self {
            Self::Rectangle(o) => o.within(rect, c),
            Self::RoundRectangle(o) => o.within(rect, c),
            Self::RectangleCurve(o) => o.within(rect, c),
            Self::RoundRectCurve(o) => o.within(rect, c),
            Self::Image(o) => o.within(rect, c),
        }
    }
}

#[derive(Debug)]
pub(crate) struct Rectangle {
    color: Color,
}

impl Default for Rectangle {
    fn default() -> Self {
        Self::new(*default_bg_color())
    }
}

impl Rectangle {
    pub(crate) fn new(color: Color) -> Self {
        Self { color }
    }

    pub(crate) fn draw(&mut self, rect: &FixedRect, dcx: &mut DrawCtx) {
        let paint = &mut dcx.paint;
        paint.set_color(self.color);
        dcx.surface.canvas().draw_rect(rect.to_rect(), paint);
    }

    pub(crate) fn within(&self, rect: &FixedRect, c: &Coord2D) -> bool {
        rect.within(c)
    }
}

#[derive(Debug)]
pub(crate) struct RoundRectangle {
    color: Color,
    x_rad: f32,
    y_rad: f32,
}

impl Default for RoundRectangle {
    fn default() -> Self {
        Self::new(*default_bg_color(), 10.0, 10.0)
    }
}

impl RoundRectangle {
    pub(crate) fn new(color: Color, x_rad: f32, y_rad: f32) -> Self {
        Self {
            color,
            x_rad,
            y_rad,
        }
    }

    pub(crate) fn with_color(color: Color) -> Self {
        Self {
            color,
            ..Default::default()
        }
    }

    fn to_rrect(&self, rect: &FixedRect) -> RRect {
        RRect::new_rect_xy(rect.to_rect(), self.x_rad, self.y_rad)
    }

    pub(crate) fn draw(&mut self, rect: &FixedRect, dcx: &mut DrawCtx) {
        let paint = &mut dcx.paint;
        paint.set_color(self.color);
        dcx.surface.canvas().draw_rrect(self.to_rrect(rect), paint);
    }

    pub(crate) fn within(&self, rect: &FixedRect, c: &Coord2D) -> bool {
        rect.within(c)
    }
}

#[derive(Debug)]
pub(crate) struct RectangleCurve {
    color: Color,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

impl Default for RectangleCurve {
    fn default() -> Self {
        Self::new(*default_border_color(), 1.0, 1.0, 1.0, 1.0)
    }
}

impl RectangleCurve {
    pub(crate) fn new(color: Color, left: f32, top: f32, right: f32, bottom: f32) -> Self {
        Self {
            color,
            left,
            top,
            right,
            bottom,
        }
    }

    pub(crate) fn with_color(color: Color) -> Self {
        Self {
            color,
            ..Default::default()
        }
    }

    pub(crate) fn draw(&mut self, rect: &FixedRect, dcx: &mut DrawCtx) {
        let paint = &mut dcx.paint;
        paint.set_color(self.color);
        dcx.surface.canvas().draw_rect(rect.to_rect(), paint);
        let r = rect
            + (
                (self.left, self.top),
                (-self.left - self.right, -self.top - self.bottom),
            );
        paint.set_color(*default_blank_color());
        dcx.surface.canvas().draw_rect(r.to_rect(), &paint);
    }

    pub(crate) fn within(&self, rect: &FixedRect, c: &Coord2D) -> bool {
        rect.within(c)
    }
}

#[derive(Debug)]
pub(crate) struct RoundRectCurve {
    color: Color,
    x_rad: f32,
    y_rad: f32,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

impl Default for RoundRectCurve {
    fn default() -> Self {
        Self::new(*default_border_color(), 0.0, 0.0, 1.0, 1.0, 1.0, 1.0)
    }
}

impl RoundRectCurve {
    pub(crate) fn new(
        color: Color,
        x_rad: f32,
        y_rad: f32,
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
    ) -> Self {
        Self {
            color,
            x_rad,
            y_rad,
            left,
            top,
            right,
            bottom,
        }
    }

    fn to_rrect(&self, rect: &FixedRect) -> RRect {
        RRect::new_rect_xy(rect.to_rect(), self.x_rad, self.y_rad)
    }

    pub(crate) fn draw(&mut self, rect: &FixedRect, dcx: &mut DrawCtx) {
        let paint = &mut dcx.paint;
        paint.set_color(self.color);
        dcx.surface.canvas().draw_rrect(self.to_rrect(rect), paint);
        let r = rect
            + (
                (self.left, self.top),
                (-self.left - self.right, -self.top - self.bottom),
            );
        paint.set_color(*default_blank_color());
        dcx.surface.canvas().draw_rrect(self.to_rrect(&r), paint);
    }

    pub(crate) fn within(&self, rect: &FixedRect, c: &Coord2D) -> bool {
        rect.within(c)
    }
}

#[derive(Debug)]
pub(crate) struct ImageHolder {
    image: Image,
}

impl ImageHolder {
    pub(crate) fn new(image: Image) -> Self {
        Self { image }
    }

    pub(crate) fn draw(&mut self, rect: &FixedRect, dcx: &mut DrawCtx) {
        dcx.surface.canvas().draw_image(&self.image, &***rect, None);
    }

    pub(crate) fn within(&self, rect: &FixedRect, c: &Coord2D) -> bool {
        rect.within(c)
    }
}

#[derive(Debug, Deref, DerefMut)]
#[debug("{:?}", buffer)]
pub(crate) struct AppearanceComposite {
    buffer: Vec<Appearance>,
}

impl Default for AppearanceComposite {
    fn default() -> Self {
        Self::new(vec![Default::default()])
    }
}

impl From<Vec<Appearance>> for AppearanceComposite {
    fn from(o: Vec<Appearance>) -> Self {
        Self::new(o)
    }
}

macro_rules! appearance_composite {
    ($t:ty, $o:tt) => {
        impl From<$t> for AppearanceComposite {
            fn from(o: $t) -> Self {
                Self::new(vec![Appearance::$o(o)])
            }
        }
    };
}

appearance_composite!(Rectangle, Rectangle);

appearance_composite!(RoundRectangle, RoundRectangle);

appearance_composite!(RectangleCurve, RectangleCurve);

appearance_composite!(RoundRectCurve, RoundRectCurve);

appearance_composite!(ImageHolder, Image);

impl AppearanceComposite {
    pub fn new(buffer: Vec<Appearance>) -> Self {
        Self { buffer }
    }

    pub(crate) fn draw(&mut self, rect: &FixedRect, dcx: &mut DrawCtx) {
        let mut i = self.buffer.iter_mut();
        while let Some(o) = i.next_back() {
            o.draw(rect, dcx);
        }
    }

    pub(crate) fn within(&self, rect: &FixedRect, c: &Coord2D) -> bool {
        for o in &self.buffer {
            if o.within(rect, c) {
                return true;
            }
        }
        false
    }
}
