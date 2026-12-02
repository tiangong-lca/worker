#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Dimension {
    Mass,
    Volume,
    Energy,
    Area,
    Length,
    Count,
    Transport,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct AnnualVolume {
    canonical: f64,
    dimension: Dimension,
}

fn unit_basis(unit: &str) -> Option<(Dimension, f64)> {
    use Dimension::{Area, Count, Energy, Length, Mass, Transport, Volume};
    match unit {
        "Mg" => return Some((Mass, 1_000.0)),
        "mg" => return Some((Mass, 1e-6)),
        "MJ" => return Some((Energy, 1.0)),
        "MWh" => return Some((Energy, 3_600.0)),
        "mL" | "ml" => return Some((Volume, 1e-6)),
        // Reject lowercase/uppercase SI prefixes whose magnitude differs from the standard unit.
        "mJ" | "mj" | "mWh" | "mwh" | "ML" => return None,
        _ => {}
    }
    match unit.to_ascii_lowercase().as_str() {
        "g" => Some((Mass, 0.001)),
        "kg" | "千克" | "公斤" => Some((Mass, 1.0)),
        "t" | "tonne" | "tonnes" | "吨" => Some((Mass, 1_000.0)),
        "cm3" | "cm^3" | "cm³" => Some((Volume, 1e-6)),
        "l" | "litre" | "liter" | "升" => Some((Volume, 0.001)),
        "m3" | "m^3" | "m³" | "立方米" => Some((Volume, 1.0)),
        "j" => Some((Energy, 1e-6)),
        "kj" => Some((Energy, 0.001)),
        "gj" => Some((Energy, 1_000.0)),
        "tj" => Some((Energy, 1_000_000.0)),
        "wh" => Some((Energy, 0.0036)),
        "kwh" => Some((Energy, 3.6)),
        "gwh" => Some((Energy, 3_600_000.0)),
        "twh" => Some((Energy, 3_600_000_000.0)),
        "m2" | "m^2" | "m²" => Some((Area, 1.0)),
        "ha" | "hectare" | "hectares" | "公顷" => Some((Area, 10_000.0)),
        "km2" | "km^2" | "km²" => Some((Area, 1_000_000.0)),
        "mm" => Some((Length, 0.001)),
        "cm" => Some((Length, 0.01)),
        "m" | "米" => Some((Length, 1.0)),
        "km" | "千米" | "公里" => Some((Length, 1_000.0)),
        "item" | "items" | "item(s)" | "unit" | "units" | "piece" | "pieces" | "件" | "个"
        | "台" => Some((Count, 1.0)),
        "kg*km" | "kg·km" => Some((Transport, 1.0)),
        "t*km" | "t·km" => Some((Transport, 1_000.0)),
        _ => None,
    }
}

fn split_leading_number(trimmed: &str) -> Option<(&str, &str)> {
    let bytes = trimmed.as_bytes();
    let mut idx = 0;
    if bytes.first() == Some(&b'+') {
        idx = 1;
    }
    let mut saw_digit = false;
    while idx < bytes.len() && (bytes[idx].is_ascii_digit() || bytes[idx] == b',') {
        if bytes[idx].is_ascii_digit() {
            saw_digit = true;
        }
        idx += 1;
    }
    if idx < bytes.len() && bytes[idx] == b'.' {
        idx += 1;
        while idx < bytes.len() && bytes[idx].is_ascii_digit() {
            saw_digit = true;
            idx += 1;
        }
    }
    if !saw_digit {
        return None;
    }
    if idx < bytes.len() && matches!(bytes[idx], b'e' | b'E') {
        let mut exp_idx = idx + 1;
        if exp_idx < bytes.len() && matches!(bytes[exp_idx], b'+' | b'-') {
            exp_idx += 1;
        }
        let exp_digits_start = exp_idx;
        while exp_idx < bytes.len() && bytes[exp_idx].is_ascii_digit() {
            exp_idx += 1;
        }
        if exp_idx > exp_digits_start {
            idx = exp_idx;
        }
    }
    let (number, rest) = trimmed.split_at(idx);
    let basis = rest.trim();
    (!basis.is_empty()).then_some((number, basis))
}

impl AnnualVolume {
    /// Only a complete amount, unit and annual period are eligible.
    pub(super) fn parse(text: &str) -> Option<Self> {
        let (number, basis) = split_leading_number(text.trim())?;
        let lowercase = basis.to_ascii_lowercase();
        let suffix = ["/year", "/yr", "/a", " per year", "/年"]
            .into_iter()
            .find(|suffix| lowercase.ends_with(suffix))?;
        let unit = basis[..basis.len() - suffix.len()].trim_end();
        let (dimension, scale) = unit_basis(unit)?;
        let (mantissa, _) = number.split_once(['e', 'E']).unwrap_or((number, ""));
        if mantissa.contains(',') {
            let (integral, fractional) = mantissa.split_once('.').unwrap_or((mantissa, ""));
            let mut groups = integral.split(',');
            let leading = groups.next()?.trim_start_matches('+');
            if !(1..=3).contains(&leading.len())
                || !leading.bytes().all(|byte| byte.is_ascii_digit())
                || !groups.all(|group| {
                    group.len() == 3 && group.bytes().all(|byte| byte.is_ascii_digit())
                })
                || !fractional.bytes().all(|byte| byte.is_ascii_digit())
            {
                return None;
            }
        }
        let canonical = number.replace(',', "").parse::<f64>().ok()? * scale;
        (canonical.is_finite() && canonical > 0.0).then_some(Self {
            canonical,
            dimension,
        })
    }

    pub(super) fn in_reference_unit(self, reference: &str) -> Option<f64> {
        let (dimension, scale) = unit_basis(reference.trim())?;
        let quantity = self.canonical / scale;
        (self.dimension == dimension && quantity.is_finite() && quantity > 0.0).then_some(quantity)
    }

    pub(super) fn agrees_with(self, other: Self) -> bool {
        self.dimension == other.dimension
            && (self.canonical - other.canonical).abs() / self.canonical.max(other.canonical)
                <= 1e-12
    }
}

#[cfg(test)]
mod tests {
    use super::AnnualVolume;

    #[test]
    fn annual_volume_requires_exact_basis_and_normalizes_dimensions() {
        assert_eq!(
            AnnualVolume::parse("1 t/year")
                .unwrap()
                .in_reference_unit("kg"),
            Some(1_000.0)
        );
        assert_eq!(
            AnnualVolume::parse("500 kg/year")
                .unwrap()
                .in_reference_unit("t"),
            Some(0.5)
        );
        assert_eq!(
            AnnualVolume::parse("1,000.5 kg/year")
                .unwrap()
                .in_reference_unit("kg"),
            Some(1_000.5)
        );
        assert_eq!(
            AnnualVolume::parse("5000t/year")
                .unwrap()
                .in_reference_unit("kg"),
            Some(5_000_000.0)
        );
        assert_eq!(
            AnnualVolume::parse("1000kg/年")
                .unwrap()
                .in_reference_unit("t"),
            Some(1.0)
        );
        assert_eq!(
            AnnualVolume::parse("1e6 kg/year")
                .unwrap()
                .in_reference_unit("t"),
            Some(1_000.0)
        );
        assert_eq!(
            AnnualVolume::parse("1 MWh per year")
                .unwrap()
                .in_reference_unit("MJ"),
            Some(3_600.0)
        );
        assert_eq!(
            AnnualVolume::parse("2 GWh/year")
                .unwrap()
                .in_reference_unit("MJ"),
            Some(7_200_000.0)
        );
        assert_eq!(
            AnnualVolume::parse("500 mg/year")
                .unwrap()
                .in_reference_unit("kg"),
            Some(0.0005)
        );
        assert_eq!(
            AnnualVolume::parse("1 Mg/year")
                .unwrap()
                .in_reference_unit("kg"),
            Some(1_000.0)
        );
        assert_eq!(
            AnnualVolume::parse("250 mL/year")
                .unwrap()
                .in_reference_unit("L"),
            Some(0.25)
        );
        assert_eq!(
            AnnualVolume::parse("2 ha/year")
                .unwrap()
                .in_reference_unit("m2"),
            Some(20_000.0)
        );
        assert_eq!(
            AnnualVolume::parse("3 km/year")
                .unwrap()
                .in_reference_unit("m"),
            Some(3_000.0)
        );
        assert_eq!(
            AnnualVolume::parse("120 台/年")
                .unwrap()
                .in_reference_unit("units"),
            Some(120.0)
        );
        assert_eq!(
            AnnualVolume::parse("1 t/year")
                .unwrap()
                .in_reference_unit("m3"),
            None
        );
        assert!(
            AnnualVolume::parse("1 t/year")
                .unwrap()
                .agrees_with(AnnualVolume::parse("1000 kg/year").unwrap())
        );
        for text in [
            "year 2024, 5000t",
            "1000 kg/year; normalization-only",
            "1000 kg",
            "1000",
            "0 kg/year",
            "1,0 kg/year",
            "1.2.3 kg/year",
            "NaN t/year",
            "1 unknown/year",
            "1 t/year plus exclusions",
            "1 mJ/year",
            "1 mj/year",
            "1 mWh/year",
            "1 mwh/year",
            "1 ML/year",
        ] {
            assert!(AnnualVolume::parse(text).is_none(), "{text}");
        }
    }
}
