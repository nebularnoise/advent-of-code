use std::collections::HashSet;

#[derive(Debug)]
enum Button {
    Digit(u8),
    Div(u8),
    Mul(u8),
    Replace(u8, u8),
    Bksp,
    Oct,
}

impl TryFrom<&str> for Button {
    type Error = String;
    fn try_from(s: &str) -> Result<Self, String> {
        let err = "uh-ho".to_owned();
        let s = s.strip_circumfix("[", "]").ok_or(err.clone())?;
        if s == "bksp" {
            return Ok(Button::Bksp);
        }
        if s == "oct" {
            return Ok(Button::Oct);
        }
        if let Some(n) = s.strip_prefix("/") {
            return Ok(Button::Div(
                u8::from_str_radix(n, 10).map_err(|_| err.clone())?,
            ));
        }
        if let Some(n) = s.strip_prefix("*") {
            return Ok(Button::Mul(
                u8::from_str_radix(n, 10).map_err(|_| err.clone())?,
            ));
        }
        if let Ok(n) = u8::from_str_radix(s, 10) {
            return Ok(Button::Digit(n));
        }
        if let Some((x, y)) = s.split_once("->") {
            let x = u8::from_str_radix(x, 10).map_err(|_| err.clone())?;
            let y = u8::from_str_radix(y, 10).map_err(|_| err.clone())?;
            return Ok(Button::Replace(x, y));
        }
        Err("uh-ho".to_owned())
    }
}

#[derive(Debug, Clone)]
struct MicrowaveBuffer(usize);

impl MicrowaveBuffer {
    fn new() -> Self {
        Self(0)
    }

    fn press(&mut self, btn: &Button) {
        match btn {
            Button::Digit(n) => {
                self.0 *= 10;
                self.0 += *n as usize;
            }
            Button::Div(n) => {
                self.0 /= *n as usize;
            }
            Button::Mul(n) => {
                self.0 *= *n as usize;
            }
            Button::Replace(a, b) => {
                self.0 = usize::from_str_radix(
                    &self.0.to_string().replace(&a.to_string(), &b.to_string()),
                    10,
                )
                .unwrap()
            }
            Button::Bksp => {
                self.0 /= 10;
            }
            Button::Oct => {
                self.0 = usize::from_str_radix(&format!("{:o}", self.0), 10).unwrap();
            }
        }
    }
}

fn main() {
    let input = "[0->9] [bksp] [1->9] [/2] [oct] [3] [2] [*9] [*5]";
    let buttons: Vec<_> = input
        .split(" ")
        .filter_map(|s| Button::try_from(s).ok())
        .collect();

    let mut possibles_values = HashSet::new();

    let mut stack: Vec<(MicrowaveBuffer, u8)> = vec![(MicrowaveBuffer::new(), 3)];
    while let Some((mw, rem)) = stack.pop() {
        possibles_values.insert(mw.0);
        if rem == 0 {
            continue;
        }

        for btn in &buttons {
            let mut mwc = mw.clone();
            mwc.press(&btn);
            stack.push((mwc, rem - 1));
        }
    }
    let pt1: usize = possibles_values.iter().sum();
    println!("pt1: {:?}", pt1);

    let mut possibles_values = HashSet::new();
    let mut visited = HashSet::new();
    let mut stack: Vec<MicrowaveBuffer> = vec![MicrowaveBuffer::new()];
    while let Some(mw) = stack.pop() {
        possibles_values.insert(mw.0);
        visited.insert(mw.0);

        for btn in &buttons {
            let mut mwc = mw.clone();
            mwc.press(&btn);
            if visited.contains(&mwc.0) {
                continue;
            }
            if mwc.0 >= 10000 {
                continue;
            }
            stack.push(mwc);
        }
    }

    let pt2: usize = possibles_values.iter().sum();
    println!("pt2: {:?}", pt2);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn oct() {
        let mut mw = MicrowaveBuffer::new();
        mw.press(&Button::Digit(1));
        mw.press(&Button::Digit(2));
        mw.press(&Button::Digit(3));
        assert_eq!(123, mw.0);

        mw.press(&Button::Oct);
        assert_eq!(173, mw.0);
    }
}
