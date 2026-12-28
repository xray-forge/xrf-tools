use std::fmt::{self, Display, Formatter};
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub};
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use xrf_bytes::LittleEndian;
use xrf_chunk::{ChunkFieldReadWrite, ChunkFieldReader, ChunkFieldWriter, ChunkRecord};
use xrf_error::{XrfError, XrfResult};

use crate::real::Real;

/// Three-component vector, the engine's `Fvector`, in `f32` (the default) or `f64`.
///
/// Only `f32` has a stored form and the engine's bit-exact routines.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Vector3d<T = f32> {
  pub x: T,
  pub y: T,
  pub z: T,
}

/// Formats as `x,y,z`, as LTX writes a vector.
impl<T: Display> Display for Vector3d<T> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{},{},{}", self.x, self.y, self.z)
  }
}

impl<T: Real> Vector3d<T> {
  pub const ZERO: Self = Self::new(T::ZERO, T::ZERO, T::ZERO);
  pub const X: Self = Self::new(T::ONE, T::ZERO, T::ZERO);
  pub const Y: Self = Self::new(T::ZERO, T::ONE, T::ZERO);
  pub const Z: Self = Self::new(T::ZERO, T::ZERO, T::ONE);
  pub const ONE: Self = Self::new(T::ONE, T::ONE, T::ONE);

  pub const fn new(x: T, y: T, z: T) -> Self {
    Self { x, y, z }
  }

  pub fn dot(&self, other: &Self) -> T {
    self.x * other.x + self.y * other.y + self.z * other.z
  }

  pub fn cross(&self, other: &Self) -> Self {
    Self::new(
      self.y * other.z - self.z * other.y,
      self.z * other.x - self.x * other.z,
      self.x * other.y - self.y * other.x,
    )
  }

  pub fn length_squared(&self) -> T {
    self.dot(self)
  }

  pub fn length(&self) -> T {
    self.length_squared().sqrt()
  }

  pub fn distance_squared(&self, other: &Self) -> T {
    (self - other).length_squared()
  }

  /// Returns the distance to `other`, as `Fvector::distance_to`, summed in the engine's order.
  pub fn distance(&self, other: &Self) -> T {
    self.distance_squared(other).sqrt()
  }

  /// Returns the direction at unit length, or zero for a vector of zero length.
  pub fn normalize_or_zero(&self) -> Self {
    let length: T = self.length();

    if length > T::ZERO { self / length } else { Self::ZERO }
  }

  /// Returns whether every component is strictly within `epsilon` of `other`'s, as `Fvector::similar`.
  pub fn similar(&self, other: &Self, epsilon: T) -> bool {
    (self.x - other.x).abs() < epsilon && (self.y - other.y).abs() < epsilon && (self.z - other.z).abs() < epsilon
  }

  /// Returns the direction at unit length, as `Fvector::normalize`: each component times
  /// `sqrt(1 / (x * x + y * y + z * z))`, in the engine's order. A zero vector gives NaN, as in the engine.
  pub fn normalize(&self) -> Self {
    let scale: T = (T::ONE / self.length_squared()).sqrt();

    Self::new(self.x * scale, self.y * scale, self.z * scale)
  }

  /// Applies [`Self::normalize`] where the square length is a normal float, and otherwise returns the vector unchanged,
  /// as `Fvector::normalize_safe`.
  pub fn normalize_safe(&self) -> Self {
    if self.length_squared() > T::MIN_POSITIVE {
      self.normalize()
    } else {
      *self
    }
  }

  /// Returns the smaller of each pair of components.
  pub fn min(&self, other: &Self) -> Self {
    Self::new(self.x.min(other.x), self.y.min(other.y), self.z.min(other.z))
  }

  /// Returns the larger of each pair of components.
  pub fn max(&self, other: &Self) -> Self {
    Self::new(self.x.max(other.x), self.y.max(other.y), self.z.max(other.z))
  }

  /// Returns the point halfway to `other`.
  pub fn midpoint(&self, other: &Self) -> Self {
    &(self + other) * T::HALF
  }

  pub fn to_array(self) -> [T; 3] {
    [self.x, self.y, self.z]
  }
}

/// The engine's bit-exact routines, in single precision unless a routine says otherwise.
impl Vector3d<f32> {
  /// Normalises in double precision, as the engine's `exact_normalize`.
  ///
  /// A very short vector is first divided by its largest component, and a zero one gives straight up.
  pub fn exact_normalize(&self) -> Self {
    let square: f64 = f64::from(self.length_squared());

    if square > f64::from(1.192_092_9e-5_f32) {
      let scale: f64 = 1.0 / square.sqrt();

      return Self::new(
        (f64::from(self.x) * scale) as f32,
        (f64::from(self.y) * scale) as f32,
        (f64::from(self.z) * scale) as f32,
      );
    }

    let [x, y, z] = self.to_array().map(f64::from);
    let [ax, ay, az] = [x.abs(), y.abs(), z.abs()];

    if ay > ax && ay >= az {
      let (x, z) = (x / ay, z / ay);
      let scale: f64 = 1.0 / (x * x + z * z + 1.0).sqrt();

      Self::new((x * scale) as f32, scale.copysign(y) as f32, (z * scale) as f32)
    } else if (ay > ax && az > ay) || (ay <= ax && az > ax) {
      let (x, y) = (x / az, y / az);
      let scale: f64 = 1.0 / (x * x + y * y + 1.0).sqrt();

      Self::new((x * scale) as f32, (y * scale) as f32, scale.copysign(z) as f32)
    } else if ax > 0.0 {
      let (y, z) = (y / ax, z / ax);
      let scale: f64 = 1.0 / (y * y + z * z + 1.0).sqrt();

      Self::new(scale.copysign(x) as f32, (y * scale) as f32, (z * scale) as f32)
    } else {
      Self::new(0.0, 1.0, 0.0)
    }
  }

  /// Returns the unit direction of a 16-bit compressed normal, `pvDecompress`, as a level AI node packs its plane
  /// normal.
  ///
  /// The top three bits are the signs of x, y and z. The other thirteen are a point on the triangle
  /// (0,0)-(0,126)-(126,0) folded into a rectangle, six bits of x above seven of y.
  ///
  /// The result matches SDK 0.7's xrCore bit for bit. The table's `1 / sqrt` is computed at extended precision and
  /// stored as a float, and each component is that float times its bits in single precision. A sign bit is forced on
  /// rather than negated, so the folded edge's z of -1 stays negative.
  pub fn from_compressed_normal(packed: u16) -> Self {
    let mut x: i32 = i32::from((packed & 0x1F80) >> 7);
    let mut y: i32 = i32::from(packed & 0x007F);

    if x + y >= 127 {
      x = 127 - x;
      y = 127 - y;
    }

    let z: i32 = 126 - x - y;
    let (xd, yd, zd): (f64, f64, f64) = (f64::from(x), f64::from(y), f64::from(z));
    let adjustment: f32 = (1.0 / (zd * zd + yd * yd + xd * xd).sqrt()) as f32;
    let component = |bits: i32, sign: u16| {
      let value: f32 = bits as f32 * adjustment;

      if packed & sign == 0 { value } else { -value.abs() }
    };

    Self::new(component(x, 0x8000), component(y, 0x4000), component(z, 0x2000))
  }

  /// Returns the 16-bit compressed normal of this direction, `pvCompress`, in the layout of
  /// [`Self::from_compressed_normal`]; the vector need not be unit length.
  ///
  /// x and y are floored to 126ths of the direction's projection, in single precision as SDK 0.7's xrCore does. The sum
  /// is taken `(z + y) + x`, since the order decides which side of a whole 126th a component lands on.
  pub fn to_compressed_normal(self) -> u16 {
    let signs: u16 = (u16::from(self.x.is_sign_negative()) << 15)
      | (u16::from(self.y.is_sign_negative()) << 14)
      | (u16::from(self.z.is_sign_negative()) << 13);
    let (x, y, z): (f32, f32, f32) = (self.x.abs(), self.y.abs(), self.z.abs());
    let scale: f32 = 126.0 / (z + y + x);
    let (mut x_bits, mut y_bits): (i32, i32) = ((x * scale).floor() as i32, (y * scale).floor() as i32);

    if x_bits >= 64 {
      x_bits = 127 - x_bits;
      y_bits = 127 - y_bits;
    }

    signs | (((x_bits << 7) | y_bits) as u16 & 0x1FFF)
  }
}

impl<T: Real> From<[T; 3]> for Vector3d<T> {
  fn from([x, y, z]: [T; 3]) -> Self {
    Self::new(x, y, z)
  }
}

impl<T: Real> From<(T, T, T)> for Vector3d<T> {
  fn from((x, y, z): (T, T, T)) -> Self {
    Self::new(x, y, z)
  }
}

impl<T: Real> Add for &Vector3d<T> {
  type Output = Vector3d<T>;

  fn add(self, other: Self) -> Vector3d<T> {
    Vector3d::new(self.x + other.x, self.y + other.y, self.z + other.z)
  }
}

impl<T: Real> AddAssign<&Self> for Vector3d<T> {
  fn add_assign(&mut self, other: &Self) {
    *self = &*self + other;
  }
}

impl<T: Real> Sub for &Vector3d<T> {
  type Output = Vector3d<T>;

  fn sub(self, other: Self) -> Vector3d<T> {
    Vector3d::new(self.x - other.x, self.y - other.y, self.z - other.z)
  }
}

impl<T: Real> Mul<T> for &Vector3d<T> {
  type Output = Vector3d<T>;

  fn mul(self, scale: T) -> Vector3d<T> {
    Vector3d::new(self.x * scale, self.y * scale, self.z * scale)
  }
}

impl<T: Real> Div<T> for &Vector3d<T> {
  type Output = Vector3d<T>;

  fn div(self, divisor: T) -> Vector3d<T> {
    Vector3d::new(self.x / divisor, self.y / divisor, self.z / divisor)
  }
}

impl<T: Real> Neg for &Vector3d<T> {
  type Output = Vector3d<T>;

  fn neg(self) -> Vector3d<T> {
    Vector3d::new(-self.x, -self.y, -self.z)
  }
}

/// Stored as `w_vec3` writes an `Fvector`: three floats as one value.
impl ChunkFieldReadWrite for Vector3d<f32> {
  #[inline]
  fn read_fields<R: ChunkFieldReader>(reader: &mut R) -> XrfResult<Self> {
    Ok(Self::from(reader.read_vector3()?))
  }

  #[inline]
  fn write_fields<W: ChunkFieldWriter>(&self, writer: &mut W) -> XrfResult {
    writer.write_vector3(self.to_array())
  }
}

/// Element of an `Fvector` array, such as a collision form's vertices.
impl ChunkRecord<12> for Vector3d<f32> {
  #[inline]
  fn decode(bytes: &[u8; 12]) -> Self {
    Self::new(
      LittleEndian::read_f32(&bytes[0..4]),
      LittleEndian::read_f32(&bytes[4..8]),
      LittleEndian::read_f32(&bytes[8..12]),
    )
  }

  #[inline]
  fn encode(&self) -> [u8; 12] {
    let mut bytes: [u8; 12] = [0; 12];

    LittleEndian::write_f32(&mut bytes[0..4], self.x);
    LittleEndian::write_f32(&mut bytes[4..8], self.y);
    LittleEndian::write_f32(&mut bytes[8..12], self.z);

    bytes
  }
}

impl<T: Real> FromStr for Vector3d<T> {
  type Err = XrfError;

  /// Parses `x,y,z` as [`Display`] writes it, allowing whitespace around each number.
  fn from_str(string: &str) -> Result<Self, Self::Err> {
    let parse = |part: &str, axis: &str| {
      part
        .trim()
        .parse::<T>()
        .map_err(|_| XrfError::invalid(format!("Failed to parse vector {axis} value '{}'", part.trim())))
    };
    let mut parts = string.split(',');

    match (parts.next(), parts.next(), parts.next(), parts.next()) {
      (Some(x), Some(y), Some(z), None) => Ok(Self::new(parse(x, "X")?, parse(y, "Y")?, parse(z, "Z")?)),
      _ => Err(XrfError::invalid(
        "Failed to parse 3d vector from string, expected 3 numbers",
      )),
    }
  }
}

#[cfg(any(test, feature = "fixtures"))]
impl Vector3d {
  /// Creates the vector used by this crate's tests and its dependants' fixtures.
  pub fn new_mock() -> Self {
    Self {
      x: 1.1150,
      y: -0.255,
      z: 1.753,
    }
  }
}

#[cfg(test)]
mod tests {
  use std::io::{Seek, SeekFrom, Write, read_to_string};
  use std::str::FromStr;

  use serde_json::to_string_pretty;
  use xrf_chunk::{ChunkReadWrite, ChunkReader, ChunkRecord, ChunkWriter};
  use xrf_error::{MapXrfErr, XrfResult};
  use xrf_fs::File;
  use xrf_testing::{FileSlice, GeneratedResources};

  use crate::vector_3d::Vector3d;

  #[test]
  fn test_read_write() -> XrfResult {
    let filename: String = String::from("read_write.chunk");
    let mut writer: ChunkWriter = ChunkWriter::new();

    let original: Vector3d = Vector3d { x: 1.5, y: 2.7, z: 3.2 };

    original.write(&mut writer)?;

    assert_eq!(writer.bytes_written(), 12);

    let bytes_written: usize = writer.flush_chunk_into(
      &mut GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), &filename))?,
      0,
    )?;

    assert_eq!(bytes_written, 12);

    let file: FileSlice = GeneratedResources::open_slice(&GeneratedResources::sample_name(file!(), &filename))?;

    assert_eq!(file.bytes_remaining(), 12 + 8);

    let mut reader: ChunkReader = ChunkReader::from_slice(file)?
      .read_child_by_index(0)
      .expect("0 index chunk to exist");

    assert_eq!(Vector3d::read(&mut reader)?, original);

    Ok(())
  }

  #[test]
  fn encodes_as_a_record_the_bytes_it_writes_as_fields() -> XrfResult {
    let original: Vector3d = Vector3d::new(1.5, -2.7, 3.2);
    let mut writer: ChunkWriter = ChunkWriter::new();

    original.write(&mut writer)?;

    assert_eq!(writer.buffer, original.encode());
    assert_eq!(Vector3d::decode(&original.encode()), original);

    Ok(())
  }

  #[test]
  fn test_arithmetic() {
    let a: Vector3d = Vector3d::new(1.0, 2.0, 3.0);
    let b: Vector3d = Vector3d::new(-2.0, 0.5, 4.0);

    assert_eq!(&a + &b, Vector3d::new(-1.0, 2.5, 7.0));
    assert_eq!(&a - &b, Vector3d::new(3.0, 1.5, -1.0));
    assert_eq!(&a * 2.0, Vector3d::new(2.0, 4.0, 6.0));
    assert_eq!(&a / 2.0, Vector3d::new(0.5, 1.0, 1.5));
    assert_eq!(-&a, Vector3d::new(-1.0, -2.0, -3.0));
    assert_eq!(a.dot(&b), 11.0);
    assert_eq!(Vector3d::X.cross(&Vector3d::Y), Vector3d::new(0.0, 0.0, 1.0));
    assert_eq!(Vector3d::new(0.0, 3.0, 4.0).length(), 5.0);
    assert_eq!(
      Vector3d::new(0.0, 3.0, 4.0).normalize_or_zero(),
      Vector3d::new(0.0, 0.6, 0.8)
    );
    assert_eq!(Vector3d::<f32>::ZERO.normalize_or_zero(), Vector3d::ZERO);
    assert_eq!(a.distance_squared(&Vector3d::new(1.0, 5.0, 7.0)), 25.0);
    assert_eq!(a.distance(&Vector3d::new(1.0, 5.0, 7.0)), 5.0);

    let mut sum: Vector3d = Vector3d::ZERO;

    sum += &a;
    sum += &b;

    assert_eq!(sum, &a + &b);
    assert_eq!(Vector3d::<f32>::Y.cross(&Vector3d::Z), Vector3d::X);
  }

  #[test]
  fn takes_each_component_on_its_own_for_bounds() {
    let a: Vector3d = Vector3d::new(1.0, -2.0, 3.0);
    let b: Vector3d = Vector3d::new(-1.0, 5.0, 3.0);

    assert_eq!(a.min(&b), Vector3d::new(-1.0, -2.0, 3.0));
    assert_eq!(a.max(&b), Vector3d::new(1.0, 5.0, 3.0));
    assert_eq!(a.midpoint(&b), Vector3d::new(0.0, 1.5, 3.0));
  }

  #[test]
  fn decompresses_a_packed_normal_as_the_engine_does() {
    let is_near = |packed: u16, expected: Vector3d| Vector3d::from_compressed_normal(packed).distance(&expected) < 1e-6;

    // Zero bits are the triangle's (0,0) corner, straight along z.
    assert!(is_near(0, Vector3d::new(0.0, 0.0, 1.0)));
    // 126 in the y bits is the (0,126) corner, straight along y, and the y sign bit flips it.
    assert!(is_near(126, Vector3d::new(0.0, 1.0, 0.0)));
    assert!(is_near(0x4000 | 126, Vector3d::new(0.0, -1.0, 0.0)));
    // A point past the fold maps back: x 63 and y 127 become 64 and 0, leaving (64, 0, 62) before normalising.
    let folded: Vector3d = Vector3d::from_compressed_normal((63 << 7) | 127);

    assert!((folded.length() - 1.0).abs() < 1e-6, "Unexpected length of {folded}");
    assert!(
      (folded.x / folded.z - 64.0 / 62.0).abs() < 1e-6,
      "Unexpected normal {folded}"
    );
    assert_eq!(folded.y, 0.0);
  }

  // With x and y summing to 127 the unfolded z is -1, which the engine's `set_negative` keeps negative.
  #[test]
  fn keeps_the_folded_edge_negative_under_its_sign_bit() {
    let unsigned: Vector3d = Vector3d::from_compressed_normal(127);
    let signed: Vector3d = Vector3d::from_compressed_normal(0x2000 | 127);

    assert!(unsigned.z < 0.0, "{unsigned}");
    assert_eq!(signed, unsigned);
  }

  #[test]
  fn compresses_a_normal_as_the_engine_does() {
    assert_eq!(Vector3d::new(0.0, 0.0, 1.0).to_compressed_normal(), 0);
    assert_eq!(Vector3d::new(0.0, 1.0, 0.0).to_compressed_normal(), 126);
    assert_eq!(Vector3d::new(0.0, -1.0, 0.0).to_compressed_normal(), 0x4000 | 126);
    // Past x's 63 the point folds: (64, 0, 62) packs as x 63 and y 127.
    assert_eq!(Vector3d::new(64.0, 0.0, 62.0).to_compressed_normal(), (63 << 7) | 127);
    // A negative zero keeps its sign bit, as `negative` reads it.
    assert_eq!(Vector3d::new(-0.0, 1.0, 0.0).to_compressed_normal(), 0x8000 | 126);
  }

  #[test]
  fn test_from_to_str() -> XrfResult {
    let original: Vector3d = Vector3d {
      x: 10.5,
      y: 20.7,
      z: 30.2,
    };

    assert_eq!(original.to_string(), "10.5,20.7,30.2");
    assert_eq!(Vector3d::from_str("10.5,20.7,30.2")?, original);

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: Vector3d = Vector3d {
      x: 10.5,
      y: 20.7,
      z: 30.2,
    };

    let mut file: File =
      GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), "serialize_deserialize.json"))?;

    file.write_all(to_string_pretty(&original).map_serialization_err()?.as_bytes())?;
    file.seek(SeekFrom::Start(0))?;

    let serialized: String = read_to_string(&mut file)?;

    assert_eq!(serialized.to_string(), serialized);
    assert_eq!(
      original,
      serde_json::from_str::<Vector3d>(&serialized).map_serialization_err()?
    );

    Ok(())
  }
}
