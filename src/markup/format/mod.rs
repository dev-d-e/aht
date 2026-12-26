use super::*;
use derive_more::Debug;
use slotmap::{DefaultKey, SecondaryMap, SlotMap};
use std::collections::{HashMap, VecDeque};

pub(super) fn accept(s: &str, err: &mut dyn ErrorTo) -> Option<ElementHolder> {
    let mut o = Builder::default();
    let mut i = s.chars();
    let mut reader = Reader::new(|| i.next());
    o.parse(&mut reader, err);
    o.rst.to_element(err)
}

#[derive(Debug, Default)]
struct TempResult {
    #[debug("[\n{}\n]",iter_to_str(tag.iter(), |o|format!("{o:?}"), "\n"))]
    tag: SlotMap<DefaultKey, String>,
    #[debug(ignore)]
    attribute: SecondaryMap<DefaultKey, HashMap<String, String>>,
    #[debug(ignore)]
    text: SecondaryMap<DefaultKey, String>,
    #[debug(ignore)]
    root: Vec<DefaultKey>,
    #[debug("[\n{}\n]", iter_to_str(subset.iter(), |o|format!("{o:?}"), "\n"))]
    subset: SecondaryMap<DefaultKey, Vec<DefaultKey>>,
    #[debug("{}", end)]
    end: String,
}

impl TempResult {
    fn add_root(&mut self, s: String) -> DefaultKey {
        let key = self.tag.insert(s);
        self.root.push(key);
        key
    }

    fn add(&mut self, upper_key: DefaultKey, s: String) -> DefaultKey {
        let key = self.tag.insert(s);
        if let Some(upper) = self.subset.get_mut(upper_key) {
            upper.push(key);
        } else {
            self.subset.insert(upper_key, vec![key]);
        }
        key
    }

    fn to_element(mut self, err: &mut dyn ErrorTo) -> Option<ElementHolder> {
        if self.root.len() == 0 {
            err.next("no element".to_string());
            return None;
        }
        let mut eh = ElementHolder::default();
        let root = self.root.clone();
        for k in root {
            if let Some(o) = self.tag.remove(k) {
                match Mark::try_from(&o) {
                    Ok(m) => {
                        let attribute = self.attribute.remove(k).unwrap_or_default();
                        let text = self.text.remove(k).unwrap_or_default();
                        let e = Element::new(m, text, AttributeHolder::from(attribute, err));
                        let rk = eh.add_root(e);
                        if let Some(j) = self.subset.remove(k) {
                            self.to_element0(j, &mut eh, rk, err);
                        }
                    }
                    Err(e) => {
                        trace!("{e}");
                        err.next(e);
                    }
                }
            }
        }
        if let Some(k) = eh.first_root()
            && self.end.len() > 0
        {
            let e = Element::new(Mark::SCRIPT, self.end, Default::default());
            eh.add(k, e);
        }
        Some(eh)
    }

    fn to_element0(
        &mut self,
        v: Vec<DefaultKey>,
        eh: &mut ElementHolder,
        upper_key: ElementKey,
        err: &mut dyn ErrorTo,
    ) {
        for k in v {
            if let Some(o) = self.tag.remove(k) {
                match Mark::try_from(&o) {
                    Ok(m) => {
                        let attribute = self.attribute.remove(k).unwrap_or_default();
                        let text = self.text.remove(k).unwrap_or_default();
                        let e = Element::new(m, text, AttributeHolder::from(attribute, err));
                        if let Some(ek) = eh.add(upper_key, e) {
                            if let Some(j) = self.subset.remove(k) {
                                self.to_element0(j, eh, ek, err);
                            }
                        }
                    }
                    Err(e) => {
                        trace!("{e}");
                        err.next(e);
                    }
                }
            }
        }
    }
}

#[derive(Default)]
struct Builder {
    rst: TempResult,
    v: Vec<DefaultKey>,
    n: usize,
}

impl Builder {
    #[inline(always)]
    fn child(&mut self) {
        self.n += 1;
    }

    #[inline(always)]
    fn upper(&mut self, n: usize) {
        self.n = self.n.saturating_sub(n);
    }

    #[inline(always)]
    fn root(&mut self, n: usize) {
        self.n = n;
    }

    #[inline(always)]
    fn tag(&mut self, s: String) {
        if self.n == 0 {
            self.v.clear();
            self.v.push(self.rst.add_root(s));
            return;
        }
        if self.n < self.v.len() {
            self.v.truncate(self.n);
        }
        if let Some(&p) = self.v.last() {
            self.v.push(self.rst.add(p, s));
        }
    }

    #[inline(always)]
    fn attribute(&mut self, k: String, v: String) {
        self.v.last().map(|&p| {
            if let Some(o) = self.rst.attribute.get_mut(p) {
                if o.contains_key(&k) {
                } else {
                    o.insert(k, v);
                }
            } else {
                let mut o = HashMap::new();
                o.insert(k, v);
                self.rst.attribute.insert(p, o);
            }
        });
    }

    #[inline(always)]
    fn text(&mut self, s: String) {
        self.v.last().map(|&p| self.rst.text.insert(p, s));
    }

    #[inline(always)]
    fn end(&mut self) -> &mut String {
        &mut self.rst.end
    }
}

impl Builder {
    fn parse(&mut self, reader: &mut Reader, err: &mut dyn ErrorTo) {
        #[repr(u8)]
        enum Step {
            Start,
            Prefix,
            UpperNum,
            RootNum,
            Tag,
            Attribute,
            Equal,
            AttrValue,
            Text,
            Slash,
            End,
            Err,
        }
        let mut n = Step::Start;
        let mut k = VecDeque::with_capacity(2);
        let Some((mut a, mut b)) = reader.next_non_whitespace() else {
            return;
        };
        loop {
            match n {
                Step::Start => {
                    if a == LT {
                        n = Step::Prefix;
                    } else {
                        n = Step::Err;
                        continue;
                    }
                }
                Step::Prefix => match a {
                    GT => {
                        err.next(format!("[{b}] null tag"));
                        n = Step::Start;
                    }
                    GRAVE_ACCENT => {
                        self.child();
                        n = Step::Tag;
                    }
                    CIRCUMFLEX_ACCENT => {
                        n = Step::UpperNum;
                    }
                    VERTICAL_LINE => {
                        n = Step::RootNum;
                    }
                    SLASH => {
                        n = Step::Slash;
                    }
                    _ if a.is_numeric() => {}
                    _ => {
                        n = Step::Tag;
                        continue;
                    }
                },
                Step::UpperNum => {
                    if a.is_numeric() {
                        let (s, r) = reader.numeric(a);
                        if let Ok(n) = to_usize(&s) {
                            self.upper(n);
                        } else {
                            self.upper(1);
                            err.next(format!("[{b}] invalid upper number: {s}"));
                        }
                        let Some(r) = r else {
                            return;
                        };
                        (a, b) = r;
                    } else {
                        self.upper(1);
                    }
                    n = Step::Tag;
                    continue;
                }
                Step::RootNum => {
                    if a.is_numeric() {
                        let (s, r) = reader.numeric(a);
                        if let Ok(n) = to_usize(&s) {
                            self.root(n);
                        } else {
                            self.root(1);
                            err.next(format!("[{b}] invalid root number: {s}"));
                        }
                        let Some(r) = r else {
                            return;
                        };
                        (a, b) = r;
                    } else {
                        self.root(1);
                    }
                    n = Step::Tag;
                    continue;
                }
                Step::Tag => {
                    if a.is_alphanumeric() {
                        let (s, r) = reader.alphanumeric(a);
                        self.tag(s);
                        let Some(r) = r else {
                            return;
                        };
                        (a, b) = r;
                        if a == GT {
                            n = Step::Text;
                        } else if a.is_whitespace() {
                            n = Step::Attribute;
                        } else {
                            n = Step::Err;
                            continue;
                        }
                    } else if a.is_whitespace() {
                    } else {
                        n = Step::Err;
                        continue;
                    }
                }
                Step::Attribute => {
                    if a.is_alphanumeric() {
                        let (s, r) = reader.alphanumeric(a);
                        k.push_back(s);
                        let Some(r) = r else {
                            return;
                        };
                        (a, b) = r;
                        n = Step::Equal;
                        if !a.is_whitespace() {
                            continue;
                        }
                    } else if a == GT {
                        if let Some(key) = k.pop_front() {
                            self.attribute(key, k.pop_front().unwrap_or_default());
                        }
                        n = Step::Text;
                    } else {
                        n = Step::Err;
                        continue;
                    }
                }
                Step::Equal => {
                    if a == EQUAL {
                        if k.len() >= 2 {
                            if let Some(key) = k.pop_front() {
                                self.attribute(key, Default::default());
                            }
                        }
                        n = Step::AttrValue;
                    } else {
                        if a.is_alphanumeric() {
                            if let Some(key) = k.pop_front() {
                                self.attribute(key, k.pop_front().unwrap_or_default());
                            }
                        }
                        n = Step::Attribute;
                        continue;
                    }
                }
                Step::AttrValue => {
                    n = Step::Attribute;
                    if a == QUOTATION {
                        let r = reader.quotation();
                        if let Some(key) = k.pop_front() {
                            self.attribute(key, r);
                        }
                    } else {
                        continue;
                    }
                }
                Step::Text => {
                    if a == LT {
                        n = Step::Prefix;
                    } else if a == GT {
                        n = Step::Err;
                        continue;
                    } else {
                        let (v, r) = reader.text(a);
                        self.text(v);
                        let Some(r) = r else {
                            return;
                        };
                        (a, b) = r;
                        n = Step::Start;
                        continue;
                    }
                }
                Step::Slash => {
                    if a == GT {
                        n = Step::End;
                    } else {
                        n = Step::Err;
                        continue;
                    }
                }
                Step::End => {
                    let r = self.end();
                    r.push(a);
                    while let Some((c, _)) = reader.next() {
                        r.push(c);
                    }
                    return;
                }
                Step::Err => {
                    err.next(format!("[{b}] invalid: {a}"));
                    while let Some((a, _)) = reader.next() {
                        if a == LT {
                            n = Step::Prefix;
                            break;
                        }
                    }
                }
            }
            let Some(r) = reader.next_non_whitespace() else {
                return;
            };
            (a, b) = r;
        }
    }
}

const CAPACITY: usize = 10;

struct Reader<'a> {
    i: usize,
    f: Box<dyn FnMut() -> Option<char> + 'a>,
}

impl<'a> Reader<'a> {
    fn new(f: impl FnMut() -> Option<char> + 'a) -> Self {
        Self {
            i: 0,
            f: Box::new(f),
        }
    }

    fn next(&mut self) -> Option<(char, usize)> {
        let c = (self.f)()?;
        let i = self.i;
        self.i += 1;
        Some((c, i))
    }

    fn next_non_whitespace(&mut self) -> Option<(char, usize)> {
        while let Some((a, b)) = self.next() {
            if !a.is_whitespace() {
                return Some((a, b));
            }
        }
        None
    }

    fn numeric(&mut self, a: char) -> (String, Option<(char, usize)>) {
        let mut s = String::with_capacity(CAPACITY);
        s.push(a);
        let mut r = None;
        while let Some((c, i)) = self.next() {
            if c.is_numeric() {
                s.push(c);
            } else {
                r.replace((c, i));
                break;
            }
        }
        (s, r)
    }

    fn alphanumeric(&mut self, a: char) -> (String, Option<(char, usize)>) {
        let mut s = String::with_capacity(CAPACITY);
        s.push(a);
        let mut r = None;
        while let Some((c, i)) = self.next() {
            if c.is_alphanumeric() || c == LOW_LINE {
                s.push(c);
            } else {
                r.replace((c, i));
                break;
            }
        }
        (s, r)
    }

    fn quotation(&mut self) -> String {
        let mut s = String::with_capacity(CAPACITY);
        while let Some((c, _)) = self.next() {
            if c == QUOTATION {
                break;
            } else if c == BACKSLASH {
                if let Some((c, _)) = self.next() {
                    match c {
                        BACKSLASH => s.push(BACKSLASH),
                        LT => s.push(LT),
                        GT => s.push(GT),
                        QUOTATION => s.push(QUOTATION),
                        APOSTROPHE => s.push(APOSTROPHE),
                        's' => s.push(SPACE),
                        'n' => s.push(LF),
                        'r' => s.push(CR),
                        _ => {}
                    }
                }
            } else {
                s.push(c);
            }
        }
        s
    }

    fn text(&mut self, a: char) -> (String, Option<(char, usize)>) {
        let mut s = String::with_capacity(CAPACITY);
        s.push(a);
        let mut r = None;
        let mut t = Vec::with_capacity(CAPACITY);
        while let Some((c, d)) = self.next() {
            if c.is_whitespace() {
                t.push(c);
                continue;
            }
            if c == LT || c == GT {
                r.replace((c, d));
                break;
            }
            if t.len() > 0 {
                t.drain(..).for_each(|e| s.push(e));
            }
            if c == BACKSLASH {
                if let Some((c, _)) = self.next() {
                    match c {
                        BACKSLASH => s.push(BACKSLASH),
                        LT => s.push(LT),
                        GT => s.push(GT),
                        QUOTATION => s.push(QUOTATION),
                        APOSTROPHE => s.push(APOSTROPHE),
                        's' => s.push(SPACE),
                        'n' => s.push(LF),
                        'r' => s.push(CR),
                        _ => {}
                    }
                }
            } else {
                s.push(c);
            }
        }
        (s, r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "<head b=0 c d= \"1 s s s s< >\" e=\"\" f=\"2\">a\\s0\\<0\\>0'0\\\"0\\s0 0  ";

    #[test]
    fn build() {
        let mut v = Vec::new();
        println!("{:?}", accept(A, &mut v));
        println!("{:?}", v);
    }
}
