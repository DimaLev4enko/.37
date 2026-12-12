//! Посилання на спільні підвирази без «чужих» чисел.
//!
//! Рішення: індекс у пулі пишеться у біективній двійковій системі, де цифри - це
//! буквально токени `37` (цифра «один») і `73` (цифра «два»), молодша цифра першою.
//! Нуля в біективній системі немає, тож кожне слово з {37, 73} - рівно одне додатне
//! число, і жодних інших чисел у файлі не з'являється. Слово закривається тим самим
//! токеном REF, що його відкрив: `REF 73 37 REF` = 2·1 + 1·2 = 4.

/// Цифра біективної двійкової системи: `false` = 37 (1), `true` = 73 (2).
pub type Digit = bool;

/// Індекс (від 1) у слово з цифр 37/73, молодша першою.
pub fn encode(mut i: u32) -> Vec<Digit> {
    assert!(i >= 1, "індекси пулу починаються з 37/37");
    let mut out = Vec::new();
    while i > 0 {
        let two = i % 2 == 0;
        out.push(two);
        i = (i - if two { 2 } else { 1 }) / 2;
    }
    out
}

pub fn decode(digits: &[Digit]) -> Option<u32> {
    let mut v: u64 = 0;
    for (k, &two) in digits.iter().enumerate() {
        let d = if two { 2 } else { 1 };
        v += d << k;
        if k > 30 || v > u32::MAX as u64 {
            return None;
        }
    }
    if digits.is_empty() { None } else { Some(v as u32) }
}

/// Скільки токенів коштує посилання: REF + цифри + REF.
pub fn cost(i: u32) -> usize {
    2 + encode(i).len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bijective() {
        for i in 1..5000 {
            assert_eq!(decode(&encode(i)), Some(i));
        }
        assert_eq!(encode(1), vec![false]);
        assert_eq!(encode(2), vec![true]);
        assert_eq!(encode(3), vec![false, false]);
        assert!(decode(&[]).is_none());
    }
}
