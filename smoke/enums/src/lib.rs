//! Dispatch enums over the traits of `smoke-traits`, across the crate
//! boundary: a `&Self` argument with a fallback, an associated type unified
//! through `Into`, a generic trait at a concrete instantiation, two traits
//! on one enum, `async` methods and `-> Self`.
#![allow(async_fn_in_trait)]
use smoke_traits::{
    Description, Device, Encoder, Format, Gate, Gated, Lend, Shape, Storage, Tiered,
};
use whichever::{dispatch, dispatchable};

#[derive(Debug, Clone)]
pub struct Square(pub u64);

#[derive(Debug, Clone)]
pub struct Circle(pub u64);

impl Shape for Square {
    fn area(&self) -> u64 {
        self.0 * self.0
    }
    fn name(&self) -> &'static str {
        "square"
    }
    fn congruent(&self, other: &Self) -> bool {
        self.0 == other.0
    }
    fn scaled(&self, factor: u64) -> Self {
        Square(self.0 * factor)
    }
}

impl Shape for Circle {
    fn area(&self) -> u64 {
        3 * self.0 * self.0
    }
    fn congruent(&self, other: &Self) -> bool {
        self.0 == other.0
    }
    fn scaled(&self, factor: u64) -> Self {
        Circle(self.0 * factor)
    }
    fn describe(&self) -> Description {
        Description("a circle")
    }
}

#[derive(Debug, Clone)]
#[dispatch(Shape)]
pub enum AnyShape {
    Square(Square),
    Circle(Circle),
}

#[derive(Debug, PartialEq)]
pub struct StorageError(pub String);

#[derive(Debug)]
pub struct DiskError;

impl From<DiskError> for StorageError {
    fn from(_: DiskError) -> Self {
        StorageError("disk".to_owned())
    }
}

pub struct Memory(pub u32);
pub struct Disk;

impl Storage for Memory {
    type Error = StorageError;
    fn load(&self, key: &str) -> Result<u32, StorageError> {
        if key == "answer" {
            return Ok(self.0);
        }
        Err(StorageError(format!("no {key}")))
    }
    async fn flush(&mut self) -> Result<(), StorageError> {
        Ok(())
    }
}

impl Storage for Disk {
    type Error = DiskError;
    fn load(&self, _key: &str) -> Result<u32, DiskError> {
        Err(DiskError)
    }
    async fn flush(&mut self) -> Result<(), DiskError> {
        Ok(())
    }
}

#[dispatch(Storage, Error = StorageError)]
pub enum AnyStorage {
    Memory(Memory),
    Disk(Disk),
}

pub struct Json;

impl Format for Json {
    type Value = u32;
}

pub struct Compact;
pub struct Pretty;

impl Encoder<Json> for Compact {
    type Output = String;
    fn encode(&self, value: &u32) -> String {
        value.to_string()
    }
}

impl Encoder<Json> for Pretty {
    type Output = String;
    fn encode(&self, value: &u32) -> String {
        format!("{value} ")
    }
    fn encode_all(&self, values: &[u32]) -> Vec<String> {
        vec![format!("{values:?}")]
    }
}

#[dispatch(Encoder<Json>)]
pub enum AnyEncoder {
    Compact(Compact),
    Pretty(Pretty),
}

/// A local trait dispatched on the same enum as the foreign `Device`.
#[dispatchable]
pub trait Peripheral: Device {
    fn ports(&self) -> Vec<u8>;
}

#[derive(Debug, Clone)]
pub struct Printer(pub u32);

impl Printer {
    /// Same name as the trait method: a method-call forward would pick it.
    pub fn kind(&self) -> &'static str {
        "inherent"
    }
}

impl Device for Printer {
    fn id(&self) -> &u32 {
        &self.0
    }
    fn with_id(&self, id: u32) -> Self {
        Printer(id)
    }
    fn kind(&self) -> &'static str {
        "printer"
    }
}

impl Peripheral for Printer {
    fn ports(&self) -> Vec<u8> {
        vec![1]
    }
}

#[derive(Debug, Clone)]
pub struct Scanner(pub u32);

impl Device for Scanner {
    fn id(&self) -> &u32 {
        &self.0
    }
    fn with_id(&self, id: u32) -> Self {
        Scanner(id)
    }
    async fn connect(&mut self) -> Result<(), String> {
        self.0 += 1;
        Ok(())
    }
}

impl Peripheral for Scanner {
    fn ports(&self) -> Vec<u8> {
        vec![]
    }
}

#[derive(Debug, Clone)]
#[whichever::dispatch(Device)]
#[whichever::dispatch(Peripheral)]
pub enum AnyDevice {
    Printer(Printer),
    Scanner(Scanner),
}

pub struct Text(pub String);
pub struct Bytes(pub Vec<u8>);

impl Lend for Text {
    type Item<'a> = &'a str;
    fn lend(&self) -> &str {
        &self.0
    }
    fn count(&self) -> usize {
        self.0.len()
    }
}

impl Lend for Bytes {
    type Item<'a> = &'a [u8];
    fn lend(&self) -> &[u8] {
        &self.0
    }
    fn count(&self) -> usize {
        self.0.len()
    }
}

#[derive(Debug, PartialEq)]
pub enum AnyItem<'a> {
    Str(&'a str),
    Bytes(&'a [u8]),
}

impl<'a> From<&'a str> for AnyItem<'a> {
    fn from(value: &'a str) -> Self {
        AnyItem::Str(value)
    }
}

impl<'a> From<&'a [u8]> for AnyItem<'a> {
    fn from(value: &'a [u8]) -> Self {
        AnyItem::Bytes(value)
    }
}

/// A generic associated type declared across the crate boundary: the GAT's
/// `where` clause travels in the carrier.
#[dispatch]
pub enum Content {
    Text(Text),
    Bytes(Bytes),
}

#[dispatch]
impl Lend for Content {
    type Item<'a>
        = AnyItem<'a>
    where
        Self: 'a;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_forward_defaults_and_match_the_same_variant() {
        let square: AnyShape = Square(3).into();
        let circle: AnyShape = Circle(1).into();
        assert_eq!((square.area(), square.name()), (9, "square"));
        assert_eq!((circle.area(), circle.name()), (3, "shape"));
        assert!(square.congruent(&Square(3).into()));
        assert!(!square.congruent(&Square(4).into()));
        assert!(!square.congruent(&circle));
        assert!(matches!(square.scaled(2), AnyShape::Square(Square(6))));
        assert_eq!(circle.describe(), Description("a circle"));
        assert_eq!(square.describe(), Description("a shape"));
    }

    #[test]
    fn storage_errors_convert_into_the_named_type() {
        let disk: AnyStorage = Disk.into();
        assert_eq!(disk.load("answer"), Err(StorageError("disk".to_owned())));
        let mut memory: AnyStorage = Memory(42).into();
        assert_eq!(memory.load("answer"), Ok(42));
        assert!(pollster::block_on(memory.flush()).is_ok());
    }

    #[test]
    fn encoders_dispatch_a_generic_trait() {
        let pretty: AnyEncoder = Pretty.into();
        assert_eq!(pretty.encode(&7), "7 ");
        assert_eq!(pretty.encode_all(&[1, 2]), vec!["[1, 2]".to_owned()]);
        assert_eq!(
            AnyEncoder::from(Compact).encode_all(&[1, 2]),
            vec!["1".to_owned(), "2".to_owned()]
        );
    }

    #[test]
    fn a_lent_item_converts_into_the_declared_type() {
        let text: Content = Text("hi".to_owned()).into();
        let bytes: Content = Bytes(vec![1, 2, 3]).into();
        assert_eq!(text.lend(), AnyItem::Str("hi"));
        assert_eq!(bytes.lend(), AnyItem::Bytes(&[1, 2, 3]));
        assert_eq!((text.count(), bytes.count()), (2, 3));
    }

    #[test]
    fn devices_implement_two_traits() {
        let printer: AnyDevice = Printer(1).into();
        assert_eq!(Device::kind(&printer), "printer");
        assert_eq!(printer.kind(), "printer");
        assert!(matches!(printer.with_id(5), AnyDevice::Printer(Printer(5))));
        assert_eq!(printer.apply(|id| id + 1), 2);
        assert_eq!(printer.ports(), vec![1]);
        let mut scanner: AnyDevice = Scanner(1).into();
        pollster::block_on(scanner.connect()).unwrap();
        assert_eq!(*scanner.id(), 2);
        assert_eq!(scanner.kind(), "device");
        assert_eq!(<AnyDevice as Device>::kinds(), &["device"]);
    }
}

/// The trait's `extra` is on and its `more` is off in `smoke-traits`; this
/// crate has neither feature, and the impl follows the trait's crate.
#[dispatch(Gated)]
pub enum AnyGated {
    Gate(Gate),
}

#[cfg(test)]
mod gated {
    use super::*;

    #[test]
    fn the_items_follow_the_traits_crate() {
        let gated = AnyGated::Gate(Gate(1));
        assert_eq!((gated.plain(), gated.extra()), (1, 2));
    }
}

/// An enum over `Tiered`, whose methods under the trait crate's `more` this
/// crate marks without a `#[cfg]`: it cannot name that feature, and the
/// marks apply in the builds where `more` is on, by whichever crate turns
/// it on, and are passed over where it is off.
#[dispatch]
pub enum AnyTiered {
    Gate(Gate),
    Number(u32),
}

#[dispatch]
impl Tiered for AnyTiered {
    #[dispatch(default)]
    fn bonus(&self) -> u32;

    #[dispatch(*)]
    fn rank(&self) -> u32;

    #[dispatch(Gate)]
    fn level(&self) -> u32 {
        9
    }
}

#[cfg(test)]
mod tiered {
    use smoke_traits::{tiers, MORE};

    use super::*;

    #[test]
    fn the_rest_of_the_trait_forwards() {
        assert_eq!(AnyTiered::Gate(Gate(1)).base(), 1);
        assert_eq!(AnyTiered::Number(2).base(), 2);
    }

    #[test]
    fn the_marks_apply_where_the_traits_crate_has_the_methods() {
        assert_eq!(
            tiers(&AnyTiered::Gate(Gate(1))),
            MORE.then_some([0, 20, 30])
        );
        assert_eq!(tiers(&AnyTiered::Number(2)), MORE.then_some([0, 21, 9]));
    }
}

/// A decorator over `Tiered` that accounts for every method of the trait
/// with `forward(..)`: it lists `rank` and `level`, which the trait has only
/// under the trait crate's `more`, without a `#[cfg]` this crate could not
/// write. Where `more` is off the entries are passed over, and where it is
/// on the methods are forwarded, with no edit to the block.
#[dispatch]
pub struct Boosted {
    inner: Gate,
}

#[dispatch(forward(rank, level))]
impl Tiered for Boosted {
    fn base(&self) -> u32 {
        self.inner.base() + 100
    }

    #[dispatch(default)]
    fn bonus(&self) -> u32;
}

#[cfg(test)]
mod accounted {
    use smoke_traits::{tiers, MORE};

    use super::*;

    #[test]
    fn the_listed_methods_are_forwarded_where_the_traits_crate_has_them() {
        let boosted = Boosted { inner: Gate(1) };
        assert_eq!(boosted.base(), 101);
        assert_eq!(tiers(&boosted), MORE.then_some([0, 20, 30]));
    }
}

/// A trait of this crate, forwarded over the other crate's `Either`.
#[dispatchable]
pub trait Weighed {
    fn weight(&self) -> u32;
}

impl Weighed for Square {
    fn weight(&self) -> u32 {
        self.0 as u32
    }
}

impl Weighed for Circle {
    fn weight(&self) -> u32 {
        2 * self.0 as u32
    }
}

/// `smoke_traits::Either`, restated: nothing is emitted for it but the
/// carrier and the impl, written for the real path.
#[dispatch(remote = smoke_traits::Either)]
#[dispatch(Weighed)]
pub enum Either<L, R> {
    Left(L),
    Right(R),
}

#[cfg(test)]
mod restated {
    use super::*;
    use smoke_traits::Either;

    #[test]
    fn the_impl_is_written_for_the_other_crates_enum() {
        let left: Either<Square, Circle> = Either::Left(Square(3));
        let right: Either<Square, Circle> = Either::Right(Circle(3));
        assert_eq!((left.weight(), right.weight()), (3, 6));
    }
}

/// `smoke_traits::Labelled`, restated with the one field the impl forwards
/// to: the real struct's `label` is left to the pattern's `..`.
#[dispatch(remote = smoke_traits::Labelled)]
#[dispatch(Weighed)]
pub struct Labelled<S> {
    shape: S,
}

#[cfg(test)]
mod restated_struct {
    use super::*;
    use smoke_traits::Labelled;

    #[test]
    fn the_impl_is_written_for_the_other_crates_struct() {
        let labelled = Labelled {
            shape: Circle(2),
            label: "wheel",
        };
        assert_eq!(labelled.weight(), 4);
        assert_eq!(labelled.label, "wheel");
    }
}
