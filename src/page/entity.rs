use super::*;
use derive_more::Debug;
use std::sync::{Arc, RwLock};

///Represents page.
#[derive(CopyGetters, Debug, Deref, DerefMut, Getters, MutGetters, Setters)]
pub struct Page {
    #[debug("{}", context.try_read().map(|o| format!("{:?}", o)).unwrap_or_default())]
    #[deref]
    #[deref_mut]
    context: Arc<RwLock<PageContext>>,
    #[debug(ignore)]
    head: Head,
    #[debug(ignore)]
    body: Body,
    #[debug(ignore)]
    callback: Vec<DrawUnitKey>,
    #[debug(ignore)]
    #[getset(get_copy = "pub", set = "pub")]
    scale_factor: f32,
}

impl Page {
    pub(crate) fn new(
        eh: ElementHolder,
        head_key: ElementKey,
        body_key: ElementKey,
        style_key: ElementKey,
        script_key: ElementKey,
    ) -> Self {
        let mut context = PageContext::new(eh, head_key, body_key, style_key, script_key);
        let head = Head::new(&mut context);
        let body = Body::new(&mut context);
        let context = Arc::new(RwLock::new(context));
        let page = Self {
            context,
            head,
            body,
            callback: Default::default(),
            scale_factor: 1.0,
        };
        page
    }

    pub(crate) fn renew(&mut self) {
        if let Ok(mut context) = self.context.write() {
            self.head = Head::new(&mut context);
            self.body = Body::new(&mut context);
        }
    }

    ///Parse a string slice.
    pub fn parse(buf: &str, err: &mut dyn ErrorTo) -> Option<Self> {
        let e = ElementHolder::parse(buf, err);
        let p = e.and_then(|e| {
            e.try_into()
                .map_err(|_| err.next("no page".to_string()))
                .ok()
        });
        p
    }

    ///Parse a string slice.
    pub fn parse_and_err(buf: &str) -> (Option<Self>, Vec<String>) {
        let mut err = Vec::new();
        (Self::parse(buf, &mut err), err)
    }

    ///Reset width and height, each number is not equal to the size of window if the coordinate is not 0.0
    pub fn resize(&mut self, width: f32, height: f32) {
        if let Ok(mut context) = self.context.write() {
            self.body.resize(width, height, &mut context);
        }
    }

    ///Reset zero point on rectangular coordinates and size. `resize`
    pub fn reset(&mut self, x: f32, y: f32, width: f32, height: f32) {
        if let Ok(mut context) = self.context.write() {
            self.body.reset(x, y, width, height, &mut context);
        }
    }

    pub(crate) fn draw_body(&mut self, surface: skia_safe::Surface) {
        if let Ok(mut context) = self.context.write() {
            self.body.draw(DrawCtx::new(surface), &mut context);
        }
    }

    ///Receive a action.
    pub fn receive_action(&mut self, a: ActionKind) {
        if let Ok(mut context) = self.context.try_write() {
            let o = ActionCtx::new(a, &mut self.callback);
            self.body.consume_action(o, &mut context);
        }
    }
}

///Represents the context of page.
#[derive(CopyGetters, Debug, Deref, DerefMut, Getters, MutGetters, Setters)]
pub struct PageContext {
    #[deref]
    #[deref_mut]
    eh: ElementHolder,
    #[getset(get_copy = "pub")]
    head_key: ElementKey,
    #[getset(get_copy = "pub")]
    body_key: ElementKey,
    #[getset(get_copy = "pub")]
    style_key: ElementKey,
    #[getset(get_copy = "pub")]
    script_key: ElementKey,
}

impl PageContext {
    fn new(
        eh: ElementHolder,
        head_key: ElementKey,
        body_key: ElementKey,
        style_key: ElementKey,
        script_key: ElementKey,
    ) -> Self {
        Self {
            eh,
            head_key,
            body_key,
            style_key,
            script_key,
        }
    }

    pub fn head_element(&self) -> Option<&Element> {
        self.eh.get(self.head_key)
    }

    pub fn body_element(&self) -> Option<&Element> {
        self.eh.get(self.body_key)
    }

    pub fn style_element(&self) -> Option<&Element> {
        self.eh.get(self.style_key)
    }

    pub fn script_element(&self) -> Option<&Element> {
        self.eh.get(self.script_key)
    }
}

///Represents the kind of action.
#[derive(Clone, Debug)]
pub enum ActionKind {
    Click(Coord2D, u8),
    DoubleClick(Coord2D, u8),
    Pressed(Coord2D, u8),
    Released(u8),
    Focused(bool),
    Cursor(Coord2D, (f32, f32)),
    CursorWithoutFocus(Coord2D, (f32, f32)),
    CursorEntered,
    CursorLeft,
    InputStr(String),
    DeleteFront(usize),
    DeleteBack(usize),
    Sweep(Coord2D, Coord2D, (f32, f32)),
}

impl ActionKind {
    pub(crate) fn set_var_cursor(&mut self, x: f32, y: f32) {
        match self {
            Self::Click(c, _)
            | Self::DoubleClick(c, _)
            | Self::Pressed(c, _)
            | Self::Cursor(c, _)
            | Self::CursorWithoutFocus(c, _) => {
                c.set_x(c.x() + x);
                c.set_y(c.y() + y);
            }
            Self::Sweep(a, b, _) => {
                a.set_x(a.x() + x);
                a.set_y(a.y() + y);
                b.set_x(b.x() + x);
                b.set_y(b.y() + y);
            }
            _ => {}
        }
    }
}
