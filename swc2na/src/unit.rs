use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Unit {
    Yoctometer,
    Zeptometer,
    Attometer,
    Femtometer,
    Picometer,
    Nanometer,
    Angstrom,
    #[default]
    Micrometer,
    Millimeter,
    Centimeter,
    Inch,
    Decimeter,
    Foot,
    Yard,
    Meter,
    Dekameter,
    Hectometer,
    Kilometer,
    Mile,
    Megameter,
    Gigameter,
    Terameter,
    Petameter,
    Parsec,
    Exameter,
    Zettameter,
    Yottameter,
}

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Unit::Yoctometer => "yoctometer",
            Unit::Zeptometer => "zeptometer",
            Unit::Attometer => "attometer",
            Unit::Femtometer => "femtometer",
            Unit::Picometer => "picometer",
            Unit::Nanometer => "nanometer",
            Unit::Angstrom => "angstrom",
            Unit::Micrometer => "micrometer",
            Unit::Millimeter => "millimeter",
            Unit::Centimeter => "centimeter",
            Unit::Inch => "inch",
            Unit::Decimeter => "decimeter",
            Unit::Foot => "foot",
            Unit::Yard => "yard",
            Unit::Meter => "meter",
            Unit::Dekameter => "dekameter",
            Unit::Hectometer => "hectometer",
            Unit::Kilometer => "kilometer",
            Unit::Mile => "mile",
            Unit::Megameter => "megameter",
            Unit::Gigameter => "gigameter",
            Unit::Terameter => "terameter",
            Unit::Petameter => "petameter",
            Unit::Parsec => "parsec",
            Unit::Exameter => "exameter",
            Unit::Zettameter => "zettameter",
            Unit::Yottameter => "yottameter",
        };
        write!(f, "{}", s)
    }
}

impl FromStr for Unit {
    type Err = crate::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "yoctometer" => Ok(Unit::Yoctometer),
            "zeptometer" => Ok(Unit::Zeptometer),
            "attometer" => Ok(Unit::Attometer),
            "femtometer" => Ok(Unit::Femtometer),
            "picometer" => Ok(Unit::Picometer),
            "nanometer" => Ok(Unit::Nanometer),
            "angstrom" => Ok(Unit::Angstrom),
            "micrometer" => Ok(Unit::Micrometer),
            "millimeter" => Ok(Unit::Millimeter),
            "centimeter" => Ok(Unit::Centimeter),
            "inch" => Ok(Unit::Inch),
            "decimeter" => Ok(Unit::Decimeter),
            "foot" => Ok(Unit::Foot),
            "yard" => Ok(Unit::Yard),
            "meter" => Ok(Unit::Meter),
            "dekameter" => Ok(Unit::Dekameter),
            "hectometer" => Ok(Unit::Hectometer),
            "kilometer" => Ok(Unit::Kilometer),
            "mile" => Ok(Unit::Mile),
            "megameter" => Ok(Unit::Megameter),
            "gigameter" => Ok(Unit::Gigameter),
            "terameter" => Ok(Unit::Terameter),
            "petameter" => Ok(Unit::Petameter),
            "parsec" => Ok(Unit::Parsec),
            "exameter" => Ok(Unit::Exameter),
            "zettameter" => Ok(Unit::Zettameter),
            "yottameter" => Ok(Unit::Yottameter),
            _ => Err(crate::Error::InvalidUnitString(s.to_string())),
        }
    }
}
