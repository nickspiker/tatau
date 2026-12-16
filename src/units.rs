//! The units: what one is, on every scale a person reads.
//!
//! Every unit is a product of whole powers of six constants, at offset zero (owner, 2026-12-15): the bit, one cycle of the hydrogen-1 hyperfine line (ν), light (c), one photon's action (h, the cycle's constant and not the radian's ħ), Boltzmann's constant (k) and the electron's charge (e).
//! Mass alone is a count: how many protium atoms.
//! Energy, force and pressure come from the line's photon and never from the atom.
//!
//! A unit is a row of those powers (`Unit`), and nothing else about it is typed: its size against the SI unit a driver measures in is derived here from the constants' own digits, as a count of doublings in fixed point.
//! A DMS reading is then a subtraction, the value's doublings less the unit's: an addend, never a factor.
//!
//! A reading below one floors and then counts up (owner, 2026-12-16: "A it is"): 50 Ω is 9.01 halvings of the resistance unit and reads `↓Stela·Stelor`, ten halvings and eleven twelfths of a doubling back.
//! The arrow belongs to the whole part, and a fraction digit always adds.

use super::{Base, DOWN, Fmt, Out, UP, digits12, dls_value, dozenal};
use core::fmt::{self, Write};

/// The fraction bits of a doubling count held in fixed point.
const Q: u32 = 56;
const FRAC: i128 = (1 << Q) - 1;

/// log2(n) in fixed point with `Q` fraction bits, floored, for n of 1 or more.
/// The mantissa is n's top 64 bits, in [2^63, 2^64); each squaring gives the next bit of the fraction (the square lies in [2^126, 2^128), and whether it reached 2^127 is the bit).
/// A square is cut to 64 bits each step, so the result is within about 2^-55 of a doubling.
pub const fn lb(n: u128) -> i128 {
    let top = 127 - n.leading_zeros();
    let mut m: u128 = if top >= 63 { n >> (top - 63) } else { n << (63 - top) };
    let mut f: i128 = 0;
    let mut i = 0;
    while i < Q {
        let p = m * m;
        f <<= 1;
        if p >> 127 != 0 {
            f |= 1;
            m = p >> 64;
        } else {
            m = p >> 63;
        }
        i += 1;
    }
    ((top as i128) << Q) | f
}

const LB_TEN: i128 = lb(10);

/// The constants in SI, each from its own digits: the doublings of a whole number less its power of ten.
/// ν is vsf's Eagle second in cycles of the line (`OSC_PER_SECOND`); c, h, k and e are exact in SI since 2019.
pub const LB_NU: i128 = lb(super::OSC_PER_SECOND as u128);
pub const LB_C: i128 = lb(299_792_458);
/// h = 6.62607015e-34 J s.
pub const LB_H: i128 = lb(662_607_015) - 42 * LB_TEN;
/// k = 1.380649e-23 J/K.
pub const LB_K: i128 = lb(1_380_649) - 29 * LB_TEN;
/// e = 1.602176634e-19 C.
pub const LB_E: i128 = lb(1_602_176_634) - 28 * LB_TEN;
/// The protium atom, 1.00782503223 u of 1.66053906660e-27 kg: the one measured constant (Photon's `PROTIUM_KG`).
pub const LB_ATOM: i128 = lb(100_782_503_223) + lb(166_053_906_660) - 49 * LB_TEN;

/// A unit: its powers of the constants, its SI unit's symbol, and how many fraction digits of a doubling a person notices on its scale.
#[derive(Clone, Copy, Debug)]
pub struct Unit {
    pub nu: i8,
    pub c: i8,
    pub h: i8,
    pub k: i8,
    pub e: i8,
    /// Protium atoms: mass alone.
    pub atom: i8,
    /// What one is, in the constants' letters (`f` the line).
    pub one: &'static str,
    /// The coherent SI unit a value is given in, and DLS writes.
    pub si: &'static str,
    /// The symbol arabic's prefixes attach to, and how many thousands of it the SI unit is (the kilogram: 1, on `g`).
    pub stem: &'static str,
    pub stem_k: u8,
    /// Whether arabic scales by prefixes (a squared or cubed unit's prefix would square or cube too, so those do not).
    pub prefixed: bool,
    /// The DMS fraction digits: a twelfth of a doubling is 5.9 %, a gross-th 0.48 %, the next 0.04 %.
    pub frac: u8,
}

impl Unit {
    const fn new(one: &'static str, si: &'static str, frac: u8) -> Unit {
        Unit { nu: 0, c: 0, h: 0, k: 0, e: 0, atom: 0, one, si, stem: si, stem_k: 0, prefixed: true, frac }
    }
    const fn nu(mut self, p: i8) -> Unit {
        self.nu = p;
        self
    }
    const fn c(mut self, p: i8) -> Unit {
        self.c = p;
        self
    }
    const fn h(mut self, p: i8) -> Unit {
        self.h = p;
        self
    }
    const fn k(mut self, p: i8) -> Unit {
        self.k = p;
        self
    }
    const fn e(mut self, p: i8) -> Unit {
        self.e = p;
        self
    }
    const fn bare(mut self) -> Unit {
        self.prefixed = false;
        self
    }
    /// The unit's size in its SI unit, as doublings in fixed point.
    pub const fn lb(&self) -> i128 {
        self.nu as i128 * LB_NU + self.c as i128 * LB_C + self.h as i128 * LB_H + self.k as i128 * LB_K + self.e as i128 * LB_E + self.atom as i128 * LB_ATOM
    }
}

/// One cycle of the line, 0.704 ns.
pub const DURATION: Unit = Unit::new("1/f", "s", 1).nu(-1);
/// The line itself, 1420 MHz.
pub const FREQUENCY: Unit = Unit::new("f", "Hz", 2).nu(1);
/// A bit a cycle.
pub const BIT_RATE: Unit = Unit::new("bit·f", "bit/s", 1).nu(1);
/// One wavelength, 21.1 cm.
pub const LENGTH: Unit = Unit::new("c/f", "m", 2).c(1).nu(-1);
pub const AREA: Unit = Unit::new("(c/f)²", "m²", 2).c(2).nu(-2).bare();
pub const VOLUME: Unit = Unit::new("(c/f)³", "m³", 2).c(3).nu(-3).bare();
/// Light.
pub const SPEED: Unit = Unit::new("c", "m/s", 2).c(1).bare();
/// Light's speed gained in a cycle.
pub const ACCELERATION: Unit = Unit::new("c·f", "m/s²", 2).c(1).nu(1).bare();
/// The line's photon, 5.87 µeV.
pub const ENERGY: Unit = Unit::new("h·f", "J", 2).h(1).nu(1);
/// A photon a cycle.
pub const POWER: Unit = Unit::new("h·f²", "W", 2).h(1).nu(2);
/// A photon a wavelength.
pub const FORCE: Unit = Unit::new("h·f²/c", "N", 2).h(1).nu(2).c(-1);
/// A photon a cubic wavelength.
pub const PRESSURE: Unit = Unit::new("h·f⁴/c³", "Pa", 3).h(1).nu(4).c(-3);
/// The photon's energy as a temperature, 0.068 K.
pub const TEMPERATURE: Unit = Unit::new("h·f/k", "K", 3).h(1).nu(1).k(-1);
/// A protium atom.
pub const MASS: Unit = Unit { atom: 1, stem: "g", stem_k: 1, ..Unit::new("¹H", "kg", 3) };
/// The electron's.
pub const CHARGE: Unit = Unit::new("e", "C", 2).e(1);
/// An electron a cycle, 0.228 nA.
pub const CURRENT: Unit = Unit::new("e·f", "A", 2).e(1).nu(1);
/// A photon's energy an electron, 5.87 µV.
pub const VOLTAGE: Unit = Unit::new("h·f/e", "V", 2).h(1).nu(1).e(-1);
/// The von Klitzing constant, 25 812.8 Ω.
pub const RESISTANCE: Unit = Unit::new("h/e²", "\u{2126}", 2).h(1).e(-2);
pub const CAPACITANCE: Unit = Unit::new("e²/(h·f)", "F", 2).e(2).h(-1).nu(-1);
pub const INDUCTANCE: Unit = Unit::new("h/(e²·f)", "H", 2).h(1).e(-2).nu(-1);
/// Twice the flux quantum.
pub const FLUX: Unit = Unit::new("h/e", "Wb", 2).h(1).e(-1);
pub const FLUX_DENSITY: Unit = Unit::new("h·f²/(e·c²)", "T", 2).h(1).nu(2).e(-1).c(-2);

/// Every unit, for a page or a test that walks them.
pub const ALL: [&Unit; 22] = [&DURATION, &FREQUENCY, &BIT_RATE, &LENGTH, &AREA, &VOLUME, &SPEED, &ACCELERATION, &ENERGY, &POWER, &FORCE, &PRESSURE, &TEMPERATURE, &MASS, &CHARGE, &CURRENT, &VOLTAGE, &RESISTANCE, &CAPACITANCE, &INDUCTANCE, &FLUX, &FLUX_DENSITY];

/// The doublings of `num / den` SI units over the unit, floored into (whole, fraction digits): the signed whole count and `frac` dozenal digits that count up from it.
/// None for a value of nothing, which has no logarithm (a zero `den` is a value that was never measured, and reads the same).
pub fn doublings(u: &Unit, num: u64, den: u64, frac: usize, digits: &mut [u8; 64]) -> Option<(i64, usize)> {
    // WHY: `lb` takes the logarithm of 1 or more; of 0 its shift count would underflow.
    // PROOF: num and den are a driver's reading and its scale, and a reading of nothing (a current of zero, a link not up) reaches here.
    if num == 0 || den == 0 {
        return None;
    }
    // A whole ratio is taken whole, so a value that is exactly so many units reads exactly that.
    let value = if num % den == 0 { lb((num / den) as u128) } else { lb(num as u128) - lb(den as u128) };
    let l = value - u.lb();
    // The shift floors and the mask is what stands above the floor, at either side of the unit.
    let whole = (l >> Q) as i64;
    let mut rest = l & FRAC;
    for d in &mut digits[..frac] {
        rest *= 12;
        *d = (rest >> Q) as u8;
        rest &= FRAC;
    }
    Some((whole, frac))
}

/// The DMS reading: the arrow of the whole part, its size in dozenal, then the fraction digits.
fn dms(w: &mut impl Write, f: Fmt, whole: i64, frac: &[u8]) -> fmt::Result {
    w.write_char(if whole < 0 { DOWN } else { UP })?;
    let mut buf = [0u8; 64];
    let k = digits12(whole.unsigned_abs() as u128, &mut buf);
    let n = k + frac.len();
    buf[k..n].copy_from_slice(frac);
    dozenal(w, f.style, &buf[..n], if frac.is_empty() { None } else { Some(k) })
}

const PREFIXES: [&str; 13] = ["a", "f", "p", "n", "\u{B5}", "m", "", "k", "M", "G", "T", "P", "E"];

/// Arabic: the value at `sig` significant digits (cut, never rounded up), with the prefix that leaves one to three digits before the point.
fn arabic(w: &mut impl Write, u: &Unit, num: u64, den: u64, sig: usize) -> fmt::Result {
    let (mut n, mut d) = (num as u128 * 1000u128.pow(u.stem_k as u32), den as u128);
    // The prefix's place in `PREFIXES`: 6 is none.
    let mut p = 6usize;
    if u.prefixed && n != 0 {
        // A step is a thousand. One up is taken only while n is below d, and d is below 2^64; one down only while a thousand d is no more than n: neither passes 2^74.
        while n < d && p > 0 {
            n *= 1000;
            p -= 1;
        }
        while n >= d * 1000 && p < 12 {
            d *= 1000;
            p += 1;
        }
    }
    let whole = n / d;
    let mut rem = n % d;
    write!(w, "{whole}")?;
    let mut have = if whole == 0 { 0 } else { whole.ilog10() as usize + 1 };
    let mut point = false;
    while have < sig && rem != 0 {
        if !point {
            w.write_char('.')?;
            point = true;
        }
        rem *= 10;
        let digit = rem / d;
        rem %= d;
        write!(w, "{digit}")?;
        if have > 0 || digit != 0 {
            have += 1;
        }
    }
    write!(w, " {}{}", PREFIXES[p], u.stem)
}

/// A QUANTITY of `num / den` of the unit's SI unit (a cell's microvolts over a million), at the unit's own fraction digits in DMS.
/// Arabic the value with its SI prefix and unit; hex the value in the SI unit, linear, three hex fraction digits, bare; DMS the doublings of the unit, signed; DLS the value in dozenal with its SI unit.
/// The value is a size: which way a current runs is the caller's word to say.
pub fn quantity(w: &mut impl Write, f: Fmt, u: &Unit, num: u64, den: u64) -> Result<Out, fmt::Error> {
    quantity_at(w, f, u, num, den, u.frac as usize)
}

/// `quantity` at `frac` DMS fraction digits (a radio's power is felt by the doubling and takes one, where a battery's takes two).
pub fn quantity_at(w: &mut impl Write, f: Fmt, u: &Unit, num: u64, den: u64, frac: usize) -> Result<Out, fmt::Error> {
    if den == 0 {
        return Ok(Out::Nothing);
    }
    match f.base {
        Base::Arabic => arabic(w, u, num, den, f.sig)?,
        Base::Hex => {
            let (n, d) = (num as u128, den as u128);
            write!(w, "{:X}.{:03X}", n / d, n % d * 4096 / d)?
        }
        Base::Dms => {
            let mut digits = [0u8; 64];
            let Some((whole, k)) = doublings(u, num, den, frac, &mut digits) else { return Ok(Out::Nothing) };
            dms(w, f, whole, &digits[..k])?;
        }
        Base::Dls => {
            dls_value(w, f.style, false, num as u128, den as u128, f.sig)?;
            write!(w, " {}", u.si)?;
        }
    }
    Ok(Out::Written)
}

/// A TEMPERATURE in millikelvin. Arabic degrees Celsius to a tenth, the ledger world's scale; the rest as `quantity` of kelvin.
pub fn temperature_mk(w: &mut impl Write, f: Fmt, mk: u64) -> Result<Out, fmt::Error> {
    if f.base == Base::Arabic {
        let tenths = (mk as i64 - 273_150).div_euclid(100);
        let (sign, t) = (if tenths < 0 { "-" } else { "" }, tenths.unsigned_abs());
        write!(w, "{sign}{}.{} \u{B0}C", t / 10, t % 10)?;
        return Ok(Out::Written);
    }
    quantity(w, f, &TEMPERATURE, mk, 1000)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Style;
    extern crate std;
    use std::string::String;

    fn q(u: &Unit, num: u64, den: u64, frac: usize) -> String {
        let mut o = String::new();
        quantity_at(&mut o, Fmt::new(Base::Dms, Style::Words), u, num, den, frac).unwrap();
        o
    }
    fn at(base: Base, u: &Unit, num: u64, den: u64) -> String {
        let mut o = String::new();
        quantity(&mut o, Fmt::new(base, Style::Words), u, num, den).unwrap();
        o
    }

    /// The landmarks, each reckoned apart from this crate in floating point from the same constants (the doublings beside each).
    #[test]
    fn landmarks() {
        assert_eq!(q(&VOLTAGE, 3870000, 1000000, 2), "↑Zila Luna·Ter Stelor"); // 19.3295
        assert_eq!(q(&VOLTAGE, 4450000, 1000000, 2), "↑Zila Luna·Lun Tera"); // 19.5309
        assert_eq!(q(&CURRENT, 350000, 1000000, 2), "↑Zilor Lun·Lun Zilor"); // 30.5184
        assert_eq!(q(&CURRENT, 1, 1, 2), "↑Zilor Lunor·Zil Tera"); // 32.0329
        assert_eq!(q(&TEMPERATURE, 303150, 1000, 3), "↑Zila Zil·Zila Teror Zil"); // 12.1186
        assert_eq!(q(&TEMPERATURE, 273150, 1000, 3), "↑Stelor·Stelor Luna Teror"); // 11.9683
        assert_eq!(q(&FREQUENCY, 5500000000, 1, 2), "↑Zila·Stelor Teror"); // 1.9531
        assert_eq!(q(&FREQUENCY, 1575420000, 1, 2), "↑Zil·Zila Stel"); // 0.1494
        assert_eq!(q(&POWER, 1, 1, 2), "↑Tera Zila·Tera Stelor"); // 49.4101
        assert_eq!(q(&POWER, 1, 10000000000000, 1), "↑Lun·Zilor"); // 6.2250
        assert_eq!(q(&ENERGY, 70300, 1, 2), "↑Luna Stelor·Stela Stelor"); // 95.9150
        assert_eq!(q(&MASS, 70, 1, 3), "↑Luna Stelor·Zil Stelor Ter"); // 95.0784
        assert_eq!(q(&LENGTH, 17, 10, 0), "↑Ter"); // 3.0098
        assert_eq!(q(&PRESSURE, 101325, 1, 3), "↑Luna Teror·Lunor Lun Zilor"); // 89.7096
        assert_eq!(q(&CHARGE, 18180, 1, 2), "↑Lun Tera·Luna Zil"); // 76.5867
    }

    /// Below one the whole part is the floor and the fraction counts up from it (owner, 2026-12-16).
    #[test]
    fn below_one_floors_then_counts_up() {
        assert_eq!(q(&RESISTANCE, 50, 1, 2), "↓Stela·Stelor Stela"); // -9.0119
        assert_eq!(q(&RESISTANCE, 50, 1, 0), "↓Stela");
        assert_eq!(q(&RESISTANCE, 1, 1, 2), "↓Zila Ter·Tera Zila"); // -14.6558
        assert_eq!(q(&FREQUENCY, 120, 1, 2), "↓Zilor Zil·Lun Zil"); // -23.4968
        assert_eq!(q(&LENGTH, 1626, 10000, 2), "↓Zila·Luna Teror"); // -0.3763
        assert_eq!(q(&ACCELERATION, 980665, 100000, 2), "↓Tera Lunor·Lunor Stel"); // -55.2693
        assert_eq!(q(&SPEED, 14, 10, 2), "↓Zilor Tera·Ter Stela"); // -27.6740
        assert_eq!(q(&BIT_RATE, 1000000000, 1, 1), "↓Zila·Teror"); // -0.5063
    }

    /// One of a unit is Zil exactly, and light is Zil on the speed scale.
    #[test]
    fn the_unit_is_zil() {
        assert_eq!(q(&FREQUENCY, crate::OSC_PER_SECOND, 1, 2), "↑Zil·Zil Zil");
        assert_eq!(q(&SPEED, 299_792_458, 1, 2), "↑Zil·Zil Zil");
        assert_eq!(q(&BIT_RATE, 2 * crate::OSC_PER_SECOND, 1, 1), "↑Zila·Zil");
        let mut o = String::new();
        assert_eq!(quantity(&mut o, Fmt::new(Base::Dms, Style::Words), &CURRENT, 0, 1).unwrap(), Out::Nothing);
    }

    /// The atom's rest energy is 2^47.18 line photons (Photon's docs/dozenal.md), and the SI units land where the table says.
    #[test]
    fn the_constants() {
        let per = |l: i128| (l * 1000 >> Q) as i64;
        assert_eq!(per(LB_ATOM + 2 * LB_C - LB_H - LB_NU), 47_183);
        assert_eq!(per(-VOLTAGE.lb()), 17_377);
        assert_eq!(per(-TEMPERATURE.lb()), 3_874);
        assert_eq!(per(-RESISTANCE.lb()), -14_656);
        assert_eq!(per(-PRESSURE.lb()), 73_080);
        assert_eq!(per(-MASS.lb()), 88_949);
        assert_eq!(per(lb(3)), 1_584);
    }

    #[test]
    fn the_linear_bases() {
        assert_eq!(at(Base::Arabic, &VOLTAGE, 3_870_000, 1_000_000), "3.87 V");
        assert_eq!(at(Base::Arabic, &CURRENT, 350_000, 1_000_000), "350 mA");
        assert_eq!(at(Base::Arabic, &FREQUENCY, 5_500_000, 1), "5.5 MHz");
        assert_eq!(at(Base::Arabic, &MASS, 70, 1), "70 kg");
        assert_eq!(at(Base::Arabic, &MASS, 1, 2000), "500 mg");
        assert_eq!(at(Base::Arabic, &SPEED, 14, 10), "1.4 m/s");
        assert_eq!(at(Base::Arabic, &RESISTANCE, 50, 1), "50 \u{2126}");
        assert_eq!(at(Base::Hex, &VOLTAGE, 7, 2), "3.800");
        assert_eq!(at(Base::Dls, &VOLTAGE, 7, 2), "↑Ter·Lun Zil V");
        let mut o = String::new();
        temperature_mk(&mut o, Fmt::new(Base::Arabic, Style::Words), 303_150).unwrap();
        assert_eq!(o, "30.0 \u{B0}C");
        let mut o = String::new();
        temperature_mk(&mut o, Fmt::new(Base::Arabic, Style::Words), 272_650).unwrap();
        assert_eq!(o, "-0.5 \u{B0}C");
    }
}
