//! Specification of the Autosar arxml file format in the form of rust data structures
//!
//! This crate exists to support the autosar-data crate.
//!
//! The Autosar data model is originally specified as .xsd files - one for each version of the standard.
//! All these separate xsd files were parsed into data structures and combined; this crate contains the
//! combined specification data of all 23 Autosar 4 standard revisions.
//!
//! ## Supported standards:
//!
//! | xsd filename        | description               |
//! |---------------------|---------------------------|
//! | `AUTOSAR_4-0-1.xsd` | AUTOSAR 4.0.1             |
//! | `AUTOSAR_4-0-2.xsd` | AUTOSAR 4.0.2             |
//! | `AUTOSAR_4-0-3.xsd` | AUTOSAR 4.0.3             |
//! | `AUTOSAR_4-1-1.xsd` | AUTOSAR 4.1.1             |
//! | `AUTOSAR_4-1-2.xsd` | AUTOSAR 4.1.2             |
//! | `AUTOSAR_4-1-3.xsd` | AUTOSAR 4.1.3             |
//! | `AUTOSAR_4-2-1.xsd` | AUTOSAR 4.2.1             |
//! | `AUTOSAR_4-2-2.xsd` | AUTOSAR 4.2.2             |
//! | `AUTOSAR_4-3-0.xsd` | AUTOSAR 4.3.0             |
//! | `AUTOSAR_00042.xsd` | AUTOSAR Adaptive 17-03    |
//! | `AUTOSAR_00043.xsd` | AUTOSAR Adaptive 17-10    |
//! | `AUTOSAR_00044.xsd` | AUTOSAR Classic 4.3.1     |
//! | `AUTOSAR_00045.xsd` | AUTOSAR Adaptive 18-03    |
//! | `AUTOSAR_00046.xsd` | AUTOSAR Classic 4.4.0 / Adaptive 18-10 |
//! | `AUTOSAR_00047.xsd` | AUTOSAR Adaptive 19-03    |
//! | `AUTOSAR_00048.xsd` | AUTOSAR 4.5.0             |
//! | `AUTOSAR_00049.xsd` | AUTOSAR R20-11            |
//! | `AUTOSAR_00050.xsd` | AUTOSAR R21-11            |
//! | `AUTOSAR_00051.xsd` | AUTOSAR R22-11            |
//! | `AUTOSAR_00052.xsd` | AUTOSAR R23-11            |
//! | `AUTOSAR_00053.xsd` | AUTOSAR R24-11            |
//! | `AUTOSAR_00054.xsd` | AUTOSAR R25-11            |
//! | `AUTOSAR_00055.xsd` | AUTOSAR R26-11            |
//!
//! ## Using the crate
//!
//! The main datatype is the [`ElementType`]. The type of the &lt;AUTOSAR&gt; element at the root of every arxml file is
//! available as `ElementType::ROOT`.
//!
//! ## Crate features
//!
//! * **docstrings** - Enables the function `ElementType::docstring`, which allows you to retrieve element documentation.
//!   This feature increases the size of the compiled code, because all docstrings are compiled in. It is disabled by default.
//!
//! ## Note
//!
//! It is not possible to directly convert between [`ElementName`]s and [`ElementType`]s, since this is an n:m mapping.
//! If the content of two differently named elements is structurally identical, then they have the same [`ElementType`];
//! on the other side there are several elements that have different content depending on the context in which they appear.
//!
//! ## Example
//!
//! ```
//! # use autosar_data_specification::*;
//! # use std::str::FromStr;
//! let root_type = ElementType::ROOT;
//!
//! // parsing an element
//! let element_name_text = "AR-PACKAGES";
//! let element_name = ElementName::from_str(element_name_text).unwrap();
//! assert_eq!(element_name, ElementName::ArPackages);
//!
//! let version_mask = AutosarVersion::Autosar_4_3_0 as u32;
//! if let Some((element_type, index_list)) = root_type.find_sub_element(
//!     element_name,
//!     version_mask
//! ) {
//!     // parsing an attribute
//!     let attribute_name = AttributeName::from_str("UUID").unwrap();
//!     if let Some(attribute_spec) = element_type.find_attribute_spec(attribute_name) {
//!         // ...
//!     }
//!
//!     // ...
//! }
//! ```
#![no_std]

#[macro_use]
extern crate alloc;
use alloc::vec::Vec;
use core::ops::BitXor;

mod attributename;
mod autosarversion;
mod elementname;
mod enumitem;
mod regex;
mod specification;

pub use attributename::{AttributeName, ParseAttributeNameError};
pub use autosarversion::{AutosarVersion, ParseAutosarVersionError};
pub use elementname::{ElementName, ParseElementNameError};
pub use enumitem::{EnumItem, ParseEnumItemError};
use specification::{
    ATTRIBUTES, AUTOSAR_ELEMENT, CHARACTER_DATA, DATATYPES, ELEMENTS, MAX_SUBELEMENT_DEPTH, REF_ITEMS,
    REFERENCE_TYPE_IDX, SUBELEMENTS, VERSION_INFO, VERSION_MASKS,
};

/// `ElementMultiplicity` specifies how often a single child element may occur within its parent
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum ElementMultiplicity {
    ZeroOrOne,
    One,
    Any,
}

/// `StdRestrict` is used to indicate if an element is restricted to either Classic or Adaptive
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum StdRestrict {
    NotRestricted,
    ClassicPlatform,
    AdaptivePlatform,
}

/// The `ContentMode` specifies what content may occur inside an element
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum ContentMode {
    /// `Sequence`: an ordered sequence of elements
    Sequence,
    /// `Choice`: a single element must be chosen from multiple options.
    /// If the multiplicity of the chosen element is `Any` then it may repeat so there might still be more than one sub element
    Choice,
    /// `Bag`: From a list of choices, choose a sub element any number of times.
    /// In this content mode all allowed sub elements may occur any number of times and in any order
    Bag,
    /// `Characters`: no sub elements are permitted, there can only be character content
    Characters,
    /// `Mixed`: both characters content and sub elements are allowed, in any order. It's basically like HTML
    Mixed,
}

/// Specifies the data type and restrictions of the character data in an element or attribute
pub enum CharacterDataSpec {
    /// The character data is an enum value; valid values are given in items and the character data must match one of these
    Enum {
        items: EnumItemList,
    },
    /// The character data is restricted to match a regular expression, which is given in text form in the field `regex`.
    Pattern {
        /// The `check_fn` is a function that validates input according to the regex.
        check_fn: fn(&[u8]) -> bool,
        // Regular expression as a string; it is only informational. Checking is performed by `check_fn`
        regex: &'static str,
        /// If a `max_length` is given, then it restricts the length (in bytes).
        max_length: Option<usize>,
    },
    /// An arbitrary string; if preserve whitespace is set, then whitespace should be preserved during parsing (see the XML standard)
    String {
        preserve_whitespace: bool,
        max_length: Option<usize>,
    },
    UnsignedInteger,
    Float,
}

/// specification of an attribute
pub struct AttributeSpec {
    /// data type of the attribute content
    pub spec: &'static CharacterDataSpec,
    /// is the attribute required to be present in its containing element
    pub required: bool,
    /// in which autosar version(s) is this attribute valid. This field is a bitmask.
    pub version: u32,
}

/// `ElementType` is an abstraction over element types in the specification.
///
/// It provides no public fields, but it has methods to get all the info needed to parse an arxml element.
#[derive(Eq, PartialEq, Clone, Copy, Hash)]
pub struct ElementType {
    /// index into the `ELEMENTS` array
    def: u16,
    /// index into the `DATATYPES` array
    typ: u16,
}

/// `GroupType` is an abstraction over groups of elements in the specification.
///
/// It provides no public fields.
#[derive(Debug, Clone, Copy)]
pub struct GroupType(u16);

/// The list of valid values of an enum, together with the versions in which each value is valid
#[derive(Clone, Copy)]
pub struct EnumItemList {
    /// enum items, each with an index into `version_masks`
    items: &'static [(EnumItem, u8)],
    version_masks: &'static [u32],
}

/// The location of a sub element inside the specification of its parent `ElementType`
///
/// In most cases this contains a single index. If the sub element is part of a nested group
/// of elements, then the location contains one index for each level of nesting.
/// It dereferences to a slice of indices.
#[derive(Clone, Copy)]
pub struct ElementIndices {
    len: usize,
    indices: [usize; MAX_SUBELEMENT_DEPTH],
}

/// An entry in the `SUBELEMENTS` table: either an element, or a group of elements
///
/// The element name is stored here, so that searching for a sub element by name does not need
/// to look up the name in `ELEMENTS`. For groups, the name is meaningless.
#[derive(Debug, Clone, Copy)]
struct SubElement {
    name: ElementName,
    /// index into `ELEMENTS`, or if the `GROUP_FLAG` is set, an index into `DATATYPES`
    def: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SubElementKind {
    Element(u16),
    Group(u16),
}

struct ElementDefinition {
    elemtype: u16,
    multiplicity: ElementMultiplicity,
    ordered: bool,
    /// index into `VERSION_MASKS`
    splittable: u8,
    restrict_std: StdRestrict,
}

struct ElementSpec {
    sub_elements: (u16, u16),
    sub_element_ver: u16,
    attributes: (u16, u16),
    attributes_ver: u16,
    character_data: Option<u16>,
    mode: ContentMode,
    ref_info: (u16, u16),
}

impl AutosarVersion {
    #[must_use]
    pub fn compatible(&self, version_mask: u32) -> bool {
        version_mask & *self as u32 != 0
    }
}

/// get the version mask from the `VERSION_INFO` table, which stores indices into `VERSION_MASKS`
#[inline]
const fn version_info(idx: usize) -> u32 {
    VERSION_MASKS[VERSION_INFO[idx] as usize]
}

const GROUP_FLAG: u16 = 0x8000;

impl SubElement {
    const fn element(name: ElementName, def: u16) -> Self {
        assert!(def & GROUP_FLAG == 0);
        Self { name, def }
    }

    const fn group(group_id: u16) -> Self {
        assert!(group_id & GROUP_FLAG == 0);
        Self {
            name: ElementName::Autosar,
            def: group_id | GROUP_FLAG,
        }
    }

    #[inline]
    const fn kind(&self) -> SubElementKind {
        if self.def & GROUP_FLAG == 0 {
            SubElementKind::Element(self.def)
        } else {
            SubElementKind::Group(self.def & !GROUP_FLAG)
        }
    }
}

impl EnumItemList {
    /// Create a new `EnumItemList`
    ///
    /// Each entry of `items` contains an enum item and an index into `version_masks`.
    /// This function is only public so that a custom specification can be created for testing.
    #[must_use]
    pub const fn new(items: &'static [(EnumItem, u8)], version_masks: &'static [u32]) -> Self {
        Self { items, version_masks }
    }

    /// get the version mask of an enum item
    ///
    /// Returns None if the item is not part of the list
    #[must_use]
    pub fn version_mask(&self, item: EnumItem) -> Option<u32> {
        self.items
            .iter()
            .find(|(list_item, _)| *list_item == item)
            .map(|(_, ver_idx)| self.version_masks[*ver_idx as usize])
    }

    /// iterate over all enum items in the list, together with the version mask of each item
    pub fn iter(&self) -> impl Iterator<Item = (EnumItem, u32)> + use<> {
        let version_masks = self.version_masks;
        self.items
            .iter()
            .map(move |(item, ver_idx)| (*item, version_masks[*ver_idx as usize]))
    }

    /// the number of items in the list
    #[must_use]
    pub const fn len(&self) -> usize {
        self.items.len()
    }

    /// is the list empty
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl core::fmt::Debug for EnumItemList {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl ElementIndices {
    const fn new() -> Self {
        Self {
            len: 0,
            indices: [0; MAX_SUBELEMENT_DEPTH],
        }
    }

    fn push(&mut self, index: usize) {
        self.indices[self.len] = index;
        self.len += 1;
    }

    fn pop(&mut self) {
        self.len -= 1;
    }
}

impl Default for ElementIndices {
    /// an empty list of indices, which does not refer to any sub element
    fn default() -> Self {
        Self::new()
    }
}

impl core::ops::Deref for ElementIndices {
    type Target = [usize];

    fn deref(&self) -> &[usize] {
        &self.indices[..self.len]
    }
}

impl AsRef<[usize]> for ElementIndices {
    fn as_ref(&self) -> &[usize] {
        self
    }
}

impl PartialEq for ElementIndices {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}

impl Eq for ElementIndices {}

impl PartialOrd for ElementIndices {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ElementIndices {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        (**self).cmp(&**other)
    }
}

impl core::hash::Hash for ElementIndices {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        (**self).hash(state);
    }
}

impl core::fmt::Debug for ElementIndices {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        (**self).fmt(f)
    }
}

impl ElementType {
    #[must_use]
    const fn new(def: u16) -> Self {
        let typ = ELEMENTS[def as usize].elemtype;
        Self { def, typ }
    }

    fn get_sub_elements(etype: u16) -> &'static [SubElement] {
        let (idx_start, idx_end) = ElementType::get_sub_element_idx(etype);
        &SUBELEMENTS[idx_start..idx_end]
    }

    const fn get_sub_element_idx(etype: u16) -> (usize, usize) {
        let (start, end) = DATATYPES[etype as usize].sub_elements;
        (start as usize, end as usize)
    }

    const fn get_sub_element_ver(etype: u16) -> usize {
        DATATYPES[etype as usize].sub_element_ver as usize
    }

    const fn get_attributes_idx(etype: u16) -> (usize, usize) {
        let (start, end) = DATATYPES[etype as usize].attributes;
        (start as usize, end as usize)
    }

    const fn get_attributes_ver(etype: u16) -> usize {
        DATATYPES[etype as usize].attributes_ver as usize
    }

    /// get the spec of a sub element from the index list
    fn get_sub_element_spec(self, element_indices: &[usize]) -> Option<(SubElementKind, u32)> {
        if element_indices.is_empty() {
            return None;
        }

        let spec = ElementType::get_sub_elements(self.typ);
        let ver_list_start = ElementType::get_sub_element_ver(self.typ);
        let mut current_spec = spec;
        let mut current_ver_list_start = ver_list_start;
        // go through the hierarchy of groups: only the final index in element_indices can refer to a SubElement::Element
        for &index in &element_indices[..element_indices.len() - 1] {
            match current_spec.get(index)?.kind() {
                SubElementKind::Element(_) => {
                    // elements are not allowed here
                    return None;
                }
                SubElementKind::Group(groupid) => {
                    current_spec = ElementType::get_sub_elements(groupid);
                    current_ver_list_start = ElementType::get_sub_element_ver(groupid);
                }
            }
        }

        let last_idx = *element_indices.last().unwrap();
        let sub_element = current_spec.get(last_idx)?;
        Some((sub_element.kind(), version_info(current_ver_list_start + last_idx)))
    }

    /// get the version mask of a sub element
    #[must_use]
    pub fn get_sub_element_version_mask(&self, element_indices: &[usize]) -> Option<u32> {
        match self.get_sub_element_spec(element_indices) {
            Some((_, version_mask)) => Some(version_mask),
            _ => None,
        }
    }

    /// get the multiplicity of a sub element within the current `ElementType`
    ///
    /// The sub element is identified by an index list, as returned by `find_sub_element()`
    #[must_use]
    pub fn get_sub_element_multiplicity(&self, element_indices: &[usize]) -> Option<ElementMultiplicity> {
        match self.get_sub_element_spec(element_indices) {
            Some((SubElementKind::Element(definition_id), _)) => Some(ELEMENTS[definition_id as usize].multiplicity),
            _ => None,
        }
    }

    /// get the `ContentMode` of the container of a sub element of the current `ElementType`
    ///
    /// The sub element is identified by an index list, as returned by `find_sub_element()`.
    /// Returns None if the index list does not identify a valid sub element.
    #[must_use]
    pub fn get_sub_element_container_mode(&self, element_indices: &[usize]) -> Option<ContentMode> {
        // validate the index list; this also rejects an empty list
        self.get_sub_element_spec(element_indices)?;
        if element_indices.len() < 2 {
            // length == 1: this element is a direct sub element, without any groups;
            Some(DATATYPES[self.typ as usize].mode)
        } else {
            let len = element_indices.len() - 1;
            if let Some((SubElementKind::Group(groupid), _)) = self.get_sub_element_spec(&element_indices[..len]) {
                Some(DATATYPES[groupid as usize].mode)
            } else {
                None
            }
        }
    }

    /// find a sub element in the specification of the current `ElementType`
    ///
    /// Note: Version here is NOT an `AutosarVersion`, it is a u32. it is a bitmask which can contain multiple `AutosarVersions`, or any version by using `u32::MAX`
    ///
    /// In almost all cases this is simple: there is a flat list of sub elements that either contains the `target_name` or not.
    /// The result in those simple cases is a vec with one entry which is the index of the element in the list.
    /// There are a handful of complicated situations though, where the list of sub elements contains groups of
    /// elements that have a different `ContentMode` than the other elements.
    ///
    /// For example:
    /// ```text
    ///     PRM-CHAR (Sequence)
    ///      -> Element: COND
    ///      -> Group (Choice)
    ///         -> Group (Sequence)
    ///             -> Group (Choice)
    ///                 -> Group (Sequence)
    ///                     -> Element: ABS
    ///                     -> Element: TOL
    ///                 -> Group (Sequence)
    ///                     -> Element: MIN
    ///                     -> Element: TYP
    ///                     -> Element: MAX
    ///             -> Element: PRM-UNIT
    ///         -> Element: TEXT
    ///      -> Element: REMARK
    /// ```
    /// When searching for TOL in PRM-CHAR, the result should be Some([1, 0, 0, 0, 1])!
    #[must_use]
    pub fn find_sub_element(&self, target_name: ElementName, version: u32) -> Option<(ElementType, ElementIndices)> {
        let mut indices = ElementIndices::new();
        let elemtype = ElementType::find_sub_element_internal(self.typ, target_name, version, &mut indices)?;
        Some((elemtype, indices))
    }

    fn find_sub_element_internal(
        etype: u16,
        target_name: ElementName,
        version: u32,
        indices: &mut ElementIndices,
    ) -> Option<ElementType> {
        let spec = ElementType::get_sub_elements(etype);
        let ver_info_start = ElementType::get_sub_element_ver(etype);

        // The sub elements of a Bag are sorted by name and never contain groups, so a binary search can be used.
        // The discriminants of ElementName are assigned in alphabetical order, so comparing them is sufficient.
        if spec.len() > BINARY_SEARCH_MIN_LEN && DATATYPES[etype as usize].mode == ContentMode::Bag {
            let target = target_name as u16;
            let start = spec.partition_point(|sub_element| (sub_element.name as u16) < target);
            // there can be several entries with the same name but different version masks
            for (cur_pos, sub_element) in spec.iter().enumerate().skip(start) {
                if sub_element.name != target_name {
                    break;
                }
                if version & version_info(ver_info_start + cur_pos) != 0 {
                    indices.push(cur_pos);
                    return Some(ElementType::new(sub_element.def));
                }
            }
            return None;
        }

        for (cur_pos, sub_element) in spec.iter().enumerate() {
            match sub_element.kind() {
                SubElementKind::Element(definition_id) => {
                    if sub_element.name == target_name && (version & version_info(ver_info_start + cur_pos) != 0) {
                        indices.push(cur_pos);
                        return Some(ElementType::new(definition_id));
                    }
                }
                SubElementKind::Group(groupid) => {
                    indices.push(cur_pos);
                    if let Some(elemtype) =
                        ElementType::find_sub_element_internal(groupid, target_name, version, indices)
                    {
                        return Some(elemtype);
                    }
                    indices.pop();
                }
            }
        }
        None
    }

    /// find the common group of two subelements of the current `ElementType`
    ///
    /// The subelements are identified by their index lists, returned by `find_sub_element`().
    /// Returns None if either of the index lists is not valid for the current `ElementType`.
    ///
    /// In simple cases without sub-groups of elements, the "common group" is simply the element group of the current `ElementType`.
    #[must_use]
    pub fn find_common_group(&self, element_indices: &[usize], element_indices2: &[usize]) -> Option<GroupType> {
        let mut result = self.typ;
        let mut prefix_len = 0;
        while element_indices.len() > prefix_len
            && element_indices2.len() > prefix_len
            && element_indices[prefix_len] == element_indices2[prefix_len]
        {
            let sub_elem = ElementType::get_sub_elements(result).get(element_indices[prefix_len])?;
            match sub_elem.kind() {
                SubElementKind::Element(_) => return Some(GroupType(result)),
                SubElementKind::Group(groupid) => {
                    result = groupid;
                }
            }
            prefix_len += 1;
        }

        Some(GroupType(result))
    }

    /// are elements of this `ElementType` named in any Autosar version
    #[must_use]
    pub fn is_named(&self) -> bool {
        self.short_name_version_mask().is_some()
    }

    pub(crate) fn short_name_version_mask(self) -> Option<u32> {
        let sub_elements = ElementType::get_sub_elements(self.typ);
        if let Some(first) = sub_elements.first()
            && first.name == ElementName::ShortName
            && let SubElementKind::Element(_) = first.kind()
        {
            let ver_idx = ElementType::get_sub_element_ver(self.typ);
            return Some(version_info(ver_idx));
        }
        None
    }

    /// are elements of this elementType named in the given Autosar version
    ///
    /// Named elements must have a SHORT-NAME sub element. For some elements this
    /// depends on the Autosar version.
    ///
    /// One example of this is END-2-END-METHOD-PROTECTION-PROPS, which was first
    /// defined in `Autosar_00048`, but only has a name in `Autosar_00050`.
    #[must_use]
    pub fn is_named_in_version(&self, version: AutosarVersion) -> bool {
        self.short_name_version_mask()
            .is_some_and(|ver_mask| version.compatible(ver_mask))
    }

    /// is the `ElementType` a reference
    #[must_use]
    pub fn is_ref(&self) -> bool {
        if let Some(idx) = DATATYPES[self.typ as usize].character_data {
            idx == REFERENCE_TYPE_IDX
        } else {
            false
        }
    }

    /// get the content mode for this `ElementType`
    #[must_use]
    pub const fn content_mode(&self) -> ContentMode {
        DATATYPES[self.typ as usize].mode
    }

    /// get the character data spec for this `ElementType`
    #[must_use]
    pub const fn chardata_spec(&self) -> Option<&'static CharacterDataSpec> {
        if let Some(chardata_id) = DATATYPES[self.typ as usize].character_data {
            Some(&CHARACTER_DATA[chardata_id as usize])
        } else {
            None
        }
    }

    /// find the spec for a single attribute by name
    #[must_use]
    pub fn find_attribute_spec(&self, attrname: AttributeName) -> Option<AttributeSpec> {
        let (idx_start, idx_end) = ElementType::get_attributes_idx(self.typ);
        let attributes = &ATTRIBUTES[idx_start..idx_end];
        if let Some((find_pos, (_, chardata_id, required))) =
            attributes.iter().enumerate().find(|(_, (name, ..))| *name == attrname)
        {
            let idx_ver_start = ElementType::get_attributes_ver(self.typ);
            let version = version_info(idx_ver_start + find_pos);
            Some(AttributeSpec {
                spec: &CHARACTER_DATA[*chardata_id as usize],
                required: *required,
                version,
            })
        } else {
            None
        }
    }

    /// create an iterator over all attribute definitions in the current `ElementType`
    #[must_use]
    pub const fn attribute_spec_iter(&self) -> AttrDefinitionsIter {
        AttrDefinitionsIter {
            type_id: self.typ,
            pos: 0,
        }
    }

    /// create an iterator over all sub elements of the current `ElementType`
    #[must_use]
    pub fn sub_element_spec_iter(&self) -> SubelemDefinitionsIter {
        SubelemDefinitionsIter {
            type_id_stack: vec![self.typ],
            indices: vec![0],
        }
    }

    /// Is this `ElementType` ordered
    ///
    /// It this is true, then the position of the sub elements of this element is semantically meaningful
    /// and they may not be sorted / re-ordered without changing the meaning of the file.
    ///
    /// An example of this is ARGUMENTS in BSW-MODULE-ENTRY. ARGUMENTS is ordered, because each of its
    /// SW-SERVICE-ARG sub elements represents a function argument
    #[must_use]
    pub const fn is_ordered(&self) -> bool {
        ELEMENTS[self.def as usize].ordered
    }

    /// Is this `ElementType` splittable
    ///
    /// This function returns a bitfield that indicates in which versions (if any) the `ElementType` is marked as splittable.
    /// A splittable element may be split across multiple arxml files
    #[must_use]
    pub const fn splittable(&self) -> u32 {
        VERSION_MASKS[ELEMENTS[self.def as usize].splittable as usize]
    }

    /// Is the current `ElementType` splittable in the given version
    ///
    /// A splittable element may be split across multiple arxml files
    #[must_use]
    pub const fn splittable_in(&self, version: AutosarVersion) -> bool {
        (self.splittable() & (version as u32)) != 0
    }

    /// Is this `ElementType` restricted to a particular edition of the Autosar standard
    ///
    /// Returns an [`StdRestrict`] enum, whose values are `ClassicPlatform`, `AdaptivePlatform`, `NotRestricted`
    #[must_use]
    pub const fn std_restriction(&self) -> StdRestrict {
        ELEMENTS[self.def as usize].restrict_std
    }

    /// find the correct `EnumItem` to use in the DEST attribute when referring from this element to the other element
    ///
    /// Returns `Some(enum_item)` if the reference is possible, and None otherwise.
    ///
    /// Example:
    ///
    /// When referring to a `<CAN-TP-CONNECTION><IDENT><SHORT-NAME>foo...`
    /// the referrring `<PHYSICAL-REQUEST-REF [...]>` must set DEST="TP-CONNECTION-IDENT"
    #[must_use]
    pub fn reference_dest_value(&self, other: &ElementType) -> Option<EnumItem> {
        // this element must be a reference, and the other element must be identifiable, otherwise it is not a valid target
        if self.is_ref() && other.is_named() {
            let dest_spec = self.find_attribute_spec(AttributeName::Dest)?.spec;
            if let CharacterDataSpec::Enum { items } = dest_spec {
                let (start, end) = DATATYPES[other.typ as usize].ref_info;
                let ref_by = &REF_ITEMS[start as usize..end as usize];
                for ref_target_value in ref_by {
                    if items.version_mask(*ref_target_value).is_some() {
                        return Some(*ref_target_value);
                    }
                }
            }
        }
        None
    }

    /// verify that the given `dest_value` is a valid enum item that can be used to refer to this element type
    #[must_use]
    pub fn verify_reference_dest(&self, dest_value: EnumItem) -> bool {
        let (start, end) = DATATYPES[self.typ as usize].ref_info;
        let values = &REF_ITEMS[start as usize..end as usize];
        values.contains(&dest_value)
    }

    #[cfg(feature = "docstrings")]
    #[must_use]
    pub const fn docstring(&self) -> &str {
        let docstring_id = specification::ELEMENT_DOCSTRING_IDS[self.def as usize] as usize;
        if docstring_id < specification::ELEMENT_DOCSTRING_OFFSETS.len() - 1 {
            let start = specification::ELEMENT_DOCSTRING_OFFSETS[docstring_id] as usize;
            let end = specification::ELEMENT_DOCSTRING_OFFSETS[docstring_id + 1] as usize;
            let (head, _) = specification::ELEMENT_DOCSTRINGS.as_bytes().split_at(end);
            let (_, docstring) = head.split_at(start);
            // the offsets are always at the boundaries between complete docstrings, so this can't fail
            match core::str::from_utf8(docstring) {
                Ok(docstring) => docstring,
                Err(_) => "",
            }
        } else {
            ""
        }
    }

    /// `ElementType::ROOT` is the root `ElementType` of the Autosar arxml document: this is the `ElementType` of the AUTOSAR element
    pub const ROOT: Self = ElementType::new(AUTOSAR_ELEMENT);
}

/// custom implementation of Debug for ElementType - make the output more compact, since the long form is not very useful
impl core::fmt::Debug for ElementType {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "ElementType({}, {})", self.def, self.typ)
    }
}

impl GroupType {
    /// get the content mode for this `GroupType`
    #[must_use]
    pub const fn content_mode(&self) -> ContentMode {
        DATATYPES[self.0 as usize].mode
    }
}

/// Iterator for attribute definitions
pub struct AttrDefinitionsIter {
    type_id: u16,
    pos: usize,
}

impl Iterator for AttrDefinitionsIter {
    type Item = (AttributeName, &'static CharacterDataSpec, bool);

    fn next(&mut self) -> Option<Self::Item> {
        let (idx_start, idx_end) = ElementType::get_attributes_idx(self.type_id);
        let cur_pos = self.pos;
        self.pos += 1;
        if idx_start + cur_pos < idx_end {
            let (name, chardata_id, required) = ATTRIBUTES[idx_start + cur_pos];
            Some((name, &CHARACTER_DATA[chardata_id as usize], required))
        } else {
            None
        }
    }
}

/// Iterator over sub element definitions
///
/// returns the tuple (name: `ElementName`, etype: `ElementType`, `version_mask`: u32, `name_version_mask`: u32)
pub struct SubelemDefinitionsIter {
    type_id_stack: Vec<u16>,
    indices: Vec<usize>,
}

impl Iterator for SubelemDefinitionsIter {
    // ElementName, elementType, version_mask, is_named
    type Item = (ElementName, ElementType, u32, u32);

    fn next(&mut self) -> Option<Self::Item> {
        if self.type_id_stack.is_empty() {
            None
        } else {
            debug_assert_eq!(self.type_id_stack.len(), self.indices.len());

            let depth = self.indices.len() - 1;
            let current_type = self.type_id_stack[depth];
            let cur_pos = self.indices[depth];
            let (start_idx, end_idx) = ElementType::get_sub_element_idx(current_type);

            if start_idx + cur_pos < end_idx {
                let sub_element = &SUBELEMENTS[start_idx + cur_pos];
                match sub_element.kind() {
                    SubElementKind::Element(idx) => {
                        // found an element, return it and advance
                        self.indices[depth] += 1;
                        let ver_idx = ElementType::get_sub_element_ver(current_type);
                        let version_mask = version_info(ver_idx + cur_pos);
                        let is_named = ElementType::new(idx).short_name_version_mask().unwrap_or(0);
                        Some((sub_element.name, ElementType::new(idx), version_mask, is_named))
                    }
                    SubElementKind::Group(groupid) => {
                        // found a group, descend into it
                        self.type_id_stack.push(groupid);
                        self.indices.push(0);
                        self.next()
                    }
                }
            } else {
                // finished processing this element / group; remove it from the stack
                self.indices.pop();
                self.type_id_stack.pop();
                if !self.indices.is_empty() {
                    self.indices[depth - 1] += 1;
                }
                self.next()
            }
        }
    }
}

// manually implement Debug for CharacterDataSpec; deriving it is not possible, because that fails on the check_fn field in ::Pattern.
// The check_fn field is simply omitted here.
impl core::fmt::Debug for CharacterDataSpec {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Enum { items } => f.debug_struct("Enum").field("items", items).finish(),
            Self::Pattern { regex, max_length, .. } => f
                .debug_struct("Pattern")
                .field("regex", regex)
                .field("max_length", max_length)
                .finish(),
            Self::String {
                preserve_whitespace,
                max_length,
            } => f
                .debug_struct("String")
                .field("preserve_whitespace", preserve_whitespace)
                .field("max_length", max_length)
                .finish(),
            Self::UnsignedInteger => write!(f, "UnsignedInteger"),
            Self::Float => write!(f, "Double"),
        }
    }
}

/// minimum length of a sub element list for which `find_sub_element` uses a binary search
const BINARY_SEARCH_MIN_LEN: usize = 16;

/// expand a version mask (u32) to a list of versions in the mask
#[must_use]
pub fn expand_version_mask(version_mask: u32) -> Vec<AutosarVersion> {
    let mut versions = vec![];
    for i in 0..u32::BITS {
        let val = 1u32 << i;
        if version_mask & val != 0
            && let Some(enum_value) = AutosarVersion::from_val(val)
        {
            versions.push(enum_value);
        }
    }

    versions
}

pub(crate) fn hashfunc(mut data: &[u8]) -> (u32, u32, u32) {
    const HASHCONST1: u32 = 0x541C_69B2; // these 4 constant values are not special, just random values
    const HASHCONST2: u32 = 0x3B17_161B;

    let mut f1 = 0x3314_3C63_u32;
    let mut f2 = 0x88B0_B21E_u32;
    while data.len() >= 4 {
        let val = u32::from_le_bytes(data[..4].try_into().unwrap());
        f1 = f1.rotate_left(5).bitxor(val).wrapping_mul(HASHCONST1);
        f2 = f2.rotate_left(6).bitxor(val).wrapping_mul(HASHCONST2);
        data = &data[4..];
    }
    if data.len() >= 2 {
        let val = u32::from(u16::from_le_bytes(data[..2].try_into().unwrap()));
        f1 = f1.rotate_left(5).bitxor(val).wrapping_mul(HASHCONST1);
        f2 = f2.rotate_left(6).bitxor(val).wrapping_mul(HASHCONST2);
        data = &data[2..];
    }
    if !data.is_empty() {
        f1 = f1.rotate_left(5).bitxor(u32::from(data[0])).wrapping_mul(HASHCONST1);
        f2 = f2.rotate_left(6).bitxor(u32::from(data[0])).wrapping_mul(HASHCONST2);
    }
    let g = f1.bitxor(f2);
    (g, f1, f2)
}

#[cfg(test)]
mod test {
    extern crate std;
    use alloc::string::ToString;
    use core::str::FromStr;
    use num_traits::FromPrimitive;
    use std::collections::HashSet;

    use super::*;

    fn get_prm_char_element_type() -> ElementType {
        let (ar_packages_type, _) = ElementType::ROOT
            .find_sub_element(ElementName::ArPackages, u32::MAX)
            .unwrap();
        let (ar_package_type, _) = ar_packages_type
            .find_sub_element(ElementName::ArPackage, u32::MAX)
            .unwrap();
        let (elements_type, _) = ar_package_type
            .find_sub_element(ElementName::Elements, u32::MAX)
            .unwrap();
        let (documentation_type, _) = elements_type
            .find_sub_element(ElementName::Documentation, u32::MAX)
            .unwrap();
        let (documentation_content_type, _) = documentation_type
            .find_sub_element(ElementName::DocumentationContent, u32::MAX)
            .unwrap();
        let (prms_type, _) = documentation_content_type
            .find_sub_element(ElementName::Prms, u32::MAX)
            .unwrap();
        let (prm_type, _) = prms_type.find_sub_element(ElementName::Prm, u32::MAX).unwrap();
        let (prm_char_type, _) = prm_type.find_sub_element(ElementName::PrmChar, u32::MAX).unwrap();

        prm_char_type
    }

    #[test]
    fn find_sub_element() {
        let prm_char_type = get_prm_char_element_type();
        let (_, indices) = prm_char_type.find_sub_element(ElementName::Tol, 0xffffffff).unwrap();
        assert_eq!(*indices, [1, 0, 0, 0, 1]);
    }

    #[test]
    fn find_sub_element_version_dependent() {
        let (ar_packages_type, _) = ElementType::ROOT
            .find_sub_element(ElementName::ArPackages, u32::MAX)
            .unwrap();
        let (ar_package_type, _) = ar_packages_type
            .find_sub_element(ElementName::ArPackage, u32::MAX)
            .unwrap();
        let (elements_type, _) = ar_package_type
            .find_sub_element(ElementName::Elements, u32::MAX)
            .unwrap();
        let (sw_base_type_type, _) = elements_type
            .find_sub_element(ElementName::SwBaseType, u32::MAX)
            .unwrap();
        let (_, indices) = sw_base_type_type
            .find_sub_element(ElementName::BaseTypeSize, AutosarVersion::Autosar_4_0_1 as u32)
            .unwrap();
        assert_eq!(*indices, [11, 0]);

        let (_, indices) = sw_base_type_type
            .find_sub_element(ElementName::BaseTypeSize, AutosarVersion::Autosar_4_1_1 as u32)
            .unwrap();
        assert_eq!(*indices, [12]);
    }

    #[test]
    fn get_sub_element_spec() {
        let prm_char_type = get_prm_char_element_type();
        let (abs_type, indices) = prm_char_type.find_sub_element(ElementName::Abs, u32::MAX).unwrap();
        let sub_elem_spec = prm_char_type.get_sub_element_spec(&indices);
        let (sub_element, _) = sub_elem_spec.unwrap();
        let SubElementKind::Element(idx) = sub_element else {
            panic!("expected an element");
        };
        assert_eq!(ElementType::new(idx), abs_type);

        // the element_indices passed to get_sub_element_spec may not be empty
        let sub_elem_spec2 = prm_char_type.get_sub_element_spec(&[]);
        assert!(sub_elem_spec2.is_none());
        // element_indices is nonsense
        let sub_elem_spec2 = prm_char_type.get_sub_element_spec(&[0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert!(sub_elem_spec2.is_none());
        // out of range indices must not cause a panic
        let sub_elem_spec2 = prm_char_type.get_sub_element_spec(&[999]);
        assert!(sub_elem_spec2.is_none());
        let sub_elem_spec2 = prm_char_type.get_sub_element_spec(&[999, 0]);
        assert!(sub_elem_spec2.is_none());
        let sub_elem_spec2 = prm_char_type.get_sub_element_spec(&[1, 999]);
        assert!(sub_elem_spec2.is_none());
    }

    #[test]
    fn get_sub_element_version_mask() {
        let prm_char_type = get_prm_char_element_type();
        let (_, indices) = prm_char_type.find_sub_element(ElementName::Abs, u32::MAX).unwrap();
        let sub_elem_spec = prm_char_type.get_sub_element_spec(&indices).unwrap();
        let version_mask2 = prm_char_type.get_sub_element_version_mask(&indices).unwrap();
        let (_, version_mask) = sub_elem_spec;
        assert_eq!(version_mask, version_mask2);

        let no_result = prm_char_type.get_sub_element_version_mask(&[]);
        assert!(no_result.is_none());
        // out of range indices must not cause a panic
        let no_result = prm_char_type.get_sub_element_version_mask(&[999]);
        assert!(no_result.is_none());
    }

    #[test]
    fn get_sub_element_multiplicity() {
        let prm_char_type = get_prm_char_element_type();
        let (_, indices) = prm_char_type.find_sub_element(ElementName::Abs, u32::MAX).unwrap();
        let sub_elem_spec = prm_char_type.get_sub_element_spec(&indices).unwrap().0;
        let multiplicity2 = prm_char_type.get_sub_element_multiplicity(&indices).unwrap();
        if let SubElementKind::Element(idx) = sub_elem_spec {
            let multiplicity = ELEMENTS[idx as usize].multiplicity;
            assert_eq!(multiplicity, multiplicity2);
        }

        let no_result = prm_char_type.get_sub_element_multiplicity(&[]);
        assert!(no_result.is_none());
        // out of range indices must not cause a panic
        let no_result = prm_char_type.get_sub_element_multiplicity(&[999]);
        assert!(no_result.is_none());
    }

    #[test]
    fn get_sub_element_container_mode() {
        let prm_char_type = get_prm_char_element_type();
        let (_, indices) = prm_char_type.find_sub_element(ElementName::Abs, u32::MAX).unwrap();
        let mode = prm_char_type.get_sub_element_container_mode(&indices).unwrap();
        assert_eq!(mode, ContentMode::Sequence);

        // an empty index list does not identify a sub element
        let no_result = prm_char_type.get_sub_element_container_mode(&[]);
        assert!(no_result.is_none());
        // an index list whose prefix refers to a plain element (COND, not a group) must not cause a panic
        let no_result = prm_char_type.get_sub_element_container_mode(&[0, 0]);
        assert!(no_result.is_none());
        // out of range indices must not cause a panic
        let no_result = prm_char_type.get_sub_element_container_mode(&[999]);
        assert!(no_result.is_none());
    }

    #[test]
    fn find_common_group() {
        let prm_char_type = get_prm_char_element_type();
        let (_, indices_abs) = prm_char_type.find_sub_element(ElementName::Abs, u32::MAX).unwrap();
        let (_, indices_tol) = prm_char_type.find_sub_element(ElementName::Tol, u32::MAX).unwrap();
        let (_, indices_min) = prm_char_type.find_sub_element(ElementName::Min, u32::MAX).unwrap();
        // see the documentation on find_sub_element for the complex structure under PRM-CHAR
        // ABS and TOL share a sequence group (top level)
        let group1 = prm_char_type.find_common_group(&indices_abs, &indices_tol).unwrap();
        assert_eq!(group1.content_mode(), ContentMode::Sequence);
        // ABS and MIN have the second level choice group in common
        let group2 = prm_char_type.find_common_group(&indices_abs, &indices_min).unwrap();
        assert_eq!(group2.content_mode(), ContentMode::Choice);

        // out of range indices in the common prefix must not cause a panic
        let no_result = prm_char_type.find_common_group(&[999, 0], &[999, 1]);
        assert!(no_result.is_none());
    }

    #[test]
    fn find_attribute_spec() {
        let AttributeSpec {
            spec,
            required,
            version,
        } = ElementType::ROOT.find_attribute_spec(AttributeName::xmlns).unwrap();
        let spec_dbgstr = format!("{:#?}", spec);
        assert!(!spec_dbgstr.is_empty());
        // xmlns in AUTOSAR is required
        assert!(required);
        // must be specified both in the first and latest versions (and every one in between - not tested)
        assert_ne!(version & AutosarVersion::Autosar_00050 as u32, 0);
        assert_ne!(version & AutosarVersion::Autosar_4_0_1 as u32, 0);
    }

    #[test]
    fn subelement_definition_iterator() {
        let (ar_packages_type, _) = ElementType::ROOT
            .find_sub_element(ElementName::ArPackages, u32::MAX)
            .unwrap();
        let (ar_package_type, _) = ar_packages_type
            .find_sub_element(ElementName::ArPackage, u32::MAX)
            .unwrap();
        let (elements_type, _) = ar_package_type
            .find_sub_element(ElementName::Elements, u32::MAX)
            .unwrap();

        let se_iter = elements_type.sub_element_spec_iter();
        assert_eq!(se_iter.count(), 711); // this test breaks when support for new versions is added

        let prm_char_type = get_prm_char_element_type();
        let pc_iter = prm_char_type.sub_element_spec_iter();
        // not all items in the sub element spec are compatible with the latest Autosar version, count only the ones that are compatible
        let compatible_count = pc_iter
            .filter(|(_, _, version_mask, _)| AutosarVersion::Autosar_00050.compatible(*version_mask))
            .count();
        assert_eq!(compatible_count, 9);
    }

    #[test]
    fn autosar_version() {
        // does from_str work correctly?
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_4-0-1.xsd").unwrap(),
            AutosarVersion::Autosar_4_0_1
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_4-0-2.xsd").unwrap(),
            AutosarVersion::Autosar_4_0_2
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_4-0-3.xsd").unwrap(),
            AutosarVersion::Autosar_4_0_3
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_4-1-1.xsd").unwrap(),
            AutosarVersion::Autosar_4_1_1
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_4-1-2.xsd").unwrap(),
            AutosarVersion::Autosar_4_1_2
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_4-1-3.xsd").unwrap(),
            AutosarVersion::Autosar_4_1_3
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_4-2-1.xsd").unwrap(),
            AutosarVersion::Autosar_4_2_1
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_4-2-2.xsd").unwrap(),
            AutosarVersion::Autosar_4_2_2
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_4-3-0.xsd").unwrap(),
            AutosarVersion::Autosar_4_3_0
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_00042.xsd").unwrap(),
            AutosarVersion::Autosar_00042
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_00043.xsd").unwrap(),
            AutosarVersion::Autosar_00043
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_00044.xsd").unwrap(),
            AutosarVersion::Autosar_00044
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_00045.xsd").unwrap(),
            AutosarVersion::Autosar_00045
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_00046.xsd").unwrap(),
            AutosarVersion::Autosar_00046
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_00047.xsd").unwrap(),
            AutosarVersion::Autosar_00047
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_00048.xsd").unwrap(),
            AutosarVersion::Autosar_00048
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_00049.xsd").unwrap(),
            AutosarVersion::Autosar_00049
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_00050.xsd").unwrap(),
            AutosarVersion::Autosar_00050
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_00051.xsd").unwrap(),
            AutosarVersion::Autosar_00051
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_00052.xsd").unwrap(),
            AutosarVersion::Autosar_00052
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_00053.xsd").unwrap(),
            AutosarVersion::Autosar_00053
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_00054.xsd").unwrap(),
            AutosarVersion::Autosar_00054
        );
        assert_eq!(
            AutosarVersion::from_str("AUTOSAR_00055.xsd").unwrap(),
            AutosarVersion::Autosar_00055
        );

        // do all the version descriptions exist & make sense?
        assert!(AutosarVersion::Autosar_4_0_1.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_4_0_2.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_4_0_3.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_4_1_1.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_4_1_2.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_4_1_3.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_4_2_1.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_4_2_2.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_4_3_0.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_00042.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_00043.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_00044.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_00045.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_00046.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_00047.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_00048.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_00049.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_00050.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_00051.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_00052.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_00053.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_00054.describe().starts_with("AUTOSAR"));
        assert!(AutosarVersion::Autosar_00055.describe().starts_with("AUTOSAR"));

        // do all the xsd file names exist?
        assert!(AutosarVersion::Autosar_4_0_1.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_4_0_2.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_4_0_3.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_4_1_1.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_4_1_2.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_4_1_3.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_4_2_1.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_4_2_2.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_4_3_0.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_00042.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_00043.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_00044.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_00045.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_00046.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_00047.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_00048.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_00049.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_00050.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_00051.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_00052.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_00053.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_00054.filename().ends_with(".xsd"));
        assert!(AutosarVersion::Autosar_00055.filename().ends_with(".xsd"));

        // to_string() should give the same result as describe()
        assert_eq!(
            AutosarVersion::Autosar_4_0_1.to_string(),
            AutosarVersion::Autosar_4_0_1.describe()
        );

        // clone impl exists
        let cloned = AutosarVersion::Autosar_00050;
        assert_eq!(cloned, AutosarVersion::Autosar_00050);

        // version parse error
        let error = AutosarVersion::from_str("something else");
        assert_eq!(format!("{:#?}", error.unwrap_err()), "ParseAutosarVersionError");

        //Autosar version implements Hash and can be inserted into HashSet / HashMap
        let mut hashset = HashSet::<AutosarVersion>::new();
        hashset.insert(AutosarVersion::Autosar_00050);
    }

    #[test]
    fn attribute_name_basics() {
        // attribute name round trip: enum -> str -> enum
        assert_eq!(
            AttributeName::Uuid,
            AttributeName::from_str(AttributeName::Uuid.to_str()).unwrap()
        );

        // to_string()
        assert_eq!(AttributeName::Uuid.to_string(), "UUID");

        // clone impl exists
        let cloned = AttributeName::Uuid;
        assert_eq!(cloned, AttributeName::Uuid);

        // attribute parse error
        let error = AttributeName::from_str("unknown attribute name");
        assert_eq!(format!("{:#?}", error.unwrap_err()), "ParseAttributeNameError");

        // attribute names implement Hash and can be inserted into HashSet / HashMap
        let mut hashset = HashSet::<AttributeName>::new();
        hashset.insert(AttributeName::Dest);
    }

    #[test]
    fn element_name_basics() {
        // element name round trip: enum -> str -> enum
        assert_eq!(
            ElementName::Autosar,
            ElementName::from_str(ElementName::Autosar.to_str()).unwrap()
        );

        // to_string()
        assert_eq!(ElementName::Autosar.to_string(), "AUTOSAR");

        // clone impl exists
        let cloned = ElementName::Autosar;
        assert_eq!(cloned, ElementName::Autosar);

        // element name parse error
        let error = ElementName::from_str("unknown element name");
        assert_eq!(format!("{:#?}", error.unwrap_err()), "ParseElementNameError");

        // element names implement Hash and can be inserted into HashSet / HashMap
        let mut hashset = HashSet::<ElementName>::new();
        hashset.insert(ElementName::Autosar);
    }

    #[test]
    fn enum_item_basics() {
        // enum item round trip: enum -> str -> enum
        assert_eq!(
            EnumItem::Default,
            EnumItem::from_str(EnumItem::Default.to_str()).unwrap()
        );

        // to_string()
        assert_eq!(EnumItem::Default.to_string(), "DEFAULT");

        // clone impl exists
        let cloned = EnumItem::Abstract;
        assert_eq!(cloned, EnumItem::Abstract);

        // enum item parse error
        let error = EnumItem::from_str("unknown enum item");
        assert_eq!(format!("{:#?}", error.unwrap_err()), "ParseEnumItemError");

        // enum items implement Hash and can be inserted into HashSet / HashMap
        let mut hashset = HashSet::<EnumItem>::new();
        hashset.insert(EnumItem::Abstract);
    }

    #[test]
    fn ordered() {
        let (ar_packages_type, _) = ElementType::ROOT
            .find_sub_element(ElementName::ArPackages, u32::MAX)
            .unwrap();
        let (ar_package_type, _) = ar_packages_type
            .find_sub_element(ElementName::ArPackage, u32::MAX)
            .unwrap();
        let (elements_type, _) = ar_package_type
            .find_sub_element(ElementName::Elements, u32::MAX)
            .unwrap();
        // BSW-MODULE-ENTRY: This class represents a single API entry (C-function prototype) into the BSW module or cluster.
        let (bsw_module_entry, _) = elements_type
            .find_sub_element(ElementName::BswModuleEntry, u32::MAX)
            .unwrap();
        // ARGUMENTS: Arguments belonging of the BswModuleEntry.
        let (arguments, _) = bsw_module_entry
            .find_sub_element(ElementName::Arguments, u32::MAX)
            .unwrap();

        assert!(!bsw_module_entry.is_ordered());
        assert!(arguments.is_ordered());
    }

    #[test]
    fn splittable() {
        let (ar_packages_type, _) = ElementType::ROOT
            .find_sub_element(ElementName::ArPackages, u32::MAX)
            .unwrap();
        let (ar_package_type, _) = ar_packages_type
            .find_sub_element(ElementName::ArPackage, u32::MAX)
            .unwrap();
        let (elements_type, _) = ar_package_type
            .find_sub_element(ElementName::Elements, u32::MAX)
            .unwrap();

        assert!(!ar_package_type.splittable_in(AutosarVersion::Autosar_00051));
        assert_ne!(ar_packages_type.splittable() & AutosarVersion::Autosar_00051 as u32, 0);
        assert!(ar_packages_type.splittable_in(AutosarVersion::Autosar_00051));
        assert_ne!(elements_type.splittable() & AutosarVersion::Autosar_00051 as u32, 0);
    }

    #[test]
    fn std_restriction() {
        let (ar_packages_type, _) = ElementType::ROOT
            .find_sub_element(ElementName::ArPackages, u32::MAX)
            .unwrap();
        let (ar_package_type, _) = ar_packages_type
            .find_sub_element(ElementName::ArPackage, u32::MAX)
            .unwrap();
        let (elements_type, _) = ar_package_type
            .find_sub_element(ElementName::Elements, u32::MAX)
            .unwrap();
        let (machine_type, _) = elements_type.find_sub_element(ElementName::Machine, u32::MAX).unwrap();
        let (defapp_timeout_type, _) = machine_type
            .find_sub_element(ElementName::DefaultApplicationTimeout, u32::MAX)
            .unwrap();

        assert_eq!(ar_package_type.std_restriction(), StdRestrict::NotRestricted);
        assert_eq!(defapp_timeout_type.std_restriction(), StdRestrict::AdaptivePlatform);
    }

    #[test]
    fn reference_dest() {
        let (ar_packages_type, _) = ElementType::ROOT
            .find_sub_element(ElementName::ArPackages, u32::MAX)
            .unwrap();
        let (ar_package_type, _) = ar_packages_type
            .find_sub_element(ElementName::ArPackage, u32::MAX)
            .unwrap();
        let (elements_type, _) = ar_package_type
            .find_sub_element(ElementName::Elements, u32::MAX)
            .unwrap();
        let (can_tp_config_type, _) = elements_type
            .find_sub_element(ElementName::CanTpConfig, u32::MAX)
            .unwrap();
        let (tp_connections_type, _) = can_tp_config_type
            .find_sub_element(ElementName::TpConnections, u32::MAX)
            .unwrap();
        let (can_tp_connection_type, _) = tp_connections_type
            .find_sub_element(ElementName::CanTpConnection, u32::MAX)
            .unwrap();
        let (ident_type, _) = can_tp_connection_type
            .find_sub_element(ElementName::Ident, u32::MAX)
            .unwrap();

        let (diagnostic_connection_type, _) = elements_type
            .find_sub_element(ElementName::DiagnosticConnection, u32::MAX)
            .unwrap();
        let (physical_request_ref_type, _) = diagnostic_connection_type
            .find_sub_element(ElementName::PhysicalRequestRef, u32::MAX)
            .unwrap();

        let ref_value = physical_request_ref_type.reference_dest_value(&ident_type).unwrap();
        assert_eq!(ref_value, EnumItem::TpConnectionIdent);
        assert!(ident_type.verify_reference_dest(ref_value));
        let invalid_ref = physical_request_ref_type.reference_dest_value(&tp_connections_type);
        assert!(invalid_ref.is_none());
    }

    #[test]
    fn traits() {
        // this test is basically nonsense - derived traits should all be ok
        // but there is no way to exclude them from coverage
        // ElementMultiplicity: Debug & Clone
        let mult = ElementMultiplicity::Any;
        let m2 = mult; // must be .clone(), otherwise the copy impl is tested instead
        assert_eq!(format!("{:#?}", mult), format!("{:#?}", m2));

        // ContentMode: Debug, Clone
        let cm = ContentMode::Sequence;
        let cm2 = cm; // must be .clone(), otherwise the copy impl is tested instead
        assert_eq!(format!("{:#?}", cm), format!("{:#?}", cm2));

        // ElementType: Debug, Clone, Eq & Hash
        let et = ElementType::ROOT;
        let et2 = et; // must be .clone(), otherwise the copy impl is tested instead
        assert_eq!(format!("{:#?}", et), format!("{:#?}", et2));
        let mut hashset = HashSet::<ElementType>::new();
        hashset.insert(et);
        let inserted = hashset.insert(et2);
        assert!(!inserted);

        // AutosarVersion: Debug, Clone, Hash
        let ver = AutosarVersion::LATEST;
        let ver2 = ver; // must be .clone(), otherwise the copy impl is tested instead
        assert_eq!(format!("{ver:#?}"), format!("{ver2:#?}"));
        let mut hashset = HashSet::<AutosarVersion>::new();
        hashset.insert(ver);
        let inserted = hashset.insert(ver2);
        assert!(!inserted);

        // ElementName: Debug, Clone, Hash
        let en = ElementName::Autosar;
        let en2 = en; // must be .clone(), otherwise the copy impl is tested instead
        assert_eq!(format!("{en:#?}"), format!("{en2:#?}"));
        let mut hashset = HashSet::<ElementName>::new();
        hashset.insert(en);
        let inserted = hashset.insert(en2);
        assert!(!inserted);

        // CharacterDataSpec: Debug
        let cdata_spec = CharacterDataSpec::String {
            preserve_whitespace: true,
            max_length: None,
        };
        let txt = format!("{cdata_spec:#?}");
        assert!(txt.starts_with("String"));
        let cdata_spec = CharacterDataSpec::Pattern {
            check_fn: crate::regex::validate_regex_1,
            regex: r"0x[0-9a-z]*",
            max_length: None,
        };
        let txt = format!("{cdata_spec:#?}");
        assert!(txt.starts_with("Pattern"));
        let cdata_spec = CharacterDataSpec::Enum {
            items: EnumItemList::new(&[(EnumItem::Custom, 0)], &[0x7e000]),
        };
        let txt = format!("{cdata_spec:#?}");
        assert!(txt.starts_with("Enum"));
        let cdata_spec = CharacterDataSpec::Float;
        let txt = format!("{cdata_spec:#?}");
        assert!(txt.starts_with("Double"));
        let cdata_spec = CharacterDataSpec::UnsignedInteger;
        let txt = format!("{cdata_spec:#?}");
        assert!(txt.starts_with("UnsignedInteger"));
    }

    #[test]
    fn test_expand_version_mask() {
        let (ar_packages_type, _) = ElementType::ROOT
            .find_sub_element(ElementName::ArPackages, u32::MAX)
            .unwrap();
        let (ar_package_type, _) = ar_packages_type
            .find_sub_element(ElementName::ArPackage, u32::MAX)
            .unwrap();
        let (elements_type, _) = ar_package_type
            .find_sub_element(ElementName::Elements, u32::MAX)
            .unwrap();
        let (_, element_indices) = elements_type
            .find_sub_element(ElementName::AdaptiveApplicationSwComponentType, u32::MAX)
            .unwrap();
        let version_mask = elements_type.get_sub_element_version_mask(&element_indices).unwrap();

        assert_eq!(
            &[
                AutosarVersion::Autosar_00042,
                AutosarVersion::Autosar_00043,
                AutosarVersion::Autosar_00044,
                AutosarVersion::Autosar_00045,
                AutosarVersion::Autosar_00046,
                AutosarVersion::Autosar_00047,
                AutosarVersion::Autosar_00048,
                AutosarVersion::Autosar_00049,
                AutosarVersion::Autosar_00050,
                AutosarVersion::Autosar_00051,
                AutosarVersion::Autosar_00052,
                AutosarVersion::Autosar_00053,
                AutosarVersion::Autosar_00054,
                AutosarVersion::Autosar_00055,
            ],
            &*expand_version_mask(version_mask)
        );
    }

    #[test]
    fn test_version_masks() {
        assert_eq!(AutosarVersion::from_u64(0x1), Some(AutosarVersion::Autosar_4_0_1));
        assert_eq!(AutosarVersion::from_u64(0x2), Some(AutosarVersion::Autosar_4_0_2));
        assert_eq!(AutosarVersion::from_u64(0x4), Some(AutosarVersion::Autosar_4_0_3));
        assert_eq!(AutosarVersion::from_u64(0x8), Some(AutosarVersion::Autosar_4_1_1));
        assert_eq!(AutosarVersion::from_u64(0x10), Some(AutosarVersion::Autosar_4_1_2));
        assert_eq!(AutosarVersion::from_u64(0x20), Some(AutosarVersion::Autosar_4_1_3));
        assert_eq!(AutosarVersion::from_u64(0x40), Some(AutosarVersion::Autosar_4_2_1));
        assert_eq!(AutosarVersion::from_u64(0x80), Some(AutosarVersion::Autosar_4_2_2));
        assert_eq!(AutosarVersion::from_u64(0x100), Some(AutosarVersion::Autosar_4_3_0));
        assert_eq!(AutosarVersion::from_u64(0x200), Some(AutosarVersion::Autosar_00042));
        assert_eq!(AutosarVersion::from_u64(0x400), Some(AutosarVersion::Autosar_00043));
        assert_eq!(AutosarVersion::from_u64(0x800), Some(AutosarVersion::Autosar_00044));
        assert_eq!(AutosarVersion::from_u64(0x1000), Some(AutosarVersion::Autosar_00045));
        assert_eq!(AutosarVersion::from_u64(0x2000), Some(AutosarVersion::Autosar_00046));
        assert_eq!(AutosarVersion::from_u64(0x4000), Some(AutosarVersion::Autosar_00047));
        assert_eq!(AutosarVersion::from_u64(0x8000), Some(AutosarVersion::Autosar_00048));
        assert_eq!(AutosarVersion::from_u64(0x10000), Some(AutosarVersion::Autosar_00049));
        assert_eq!(AutosarVersion::from_u64(0x20000), Some(AutosarVersion::Autosar_00050));
        assert_eq!(AutosarVersion::from_u64(0x40000), Some(AutosarVersion::Autosar_00051));
        assert_eq!(AutosarVersion::from_u64(0x80000), Some(AutosarVersion::Autosar_00052));
        assert_eq!(AutosarVersion::from_u64(0x100000), Some(AutosarVersion::Autosar_00053));
        assert_eq!(AutosarVersion::from_u64(0x200000), Some(AutosarVersion::Autosar_00054));
        assert_eq!(AutosarVersion::from_u64(0x400000), Some(AutosarVersion::Autosar_00055));
        // invalid version mask: more than one bit set
        assert_eq!(AutosarVersion::from_u64(0xF), None);

        // FromPrimitive also provides from_i64
        assert_eq!(AutosarVersion::from_i64(0x1), Some(AutosarVersion::Autosar_4_0_1));
        assert_eq!(AutosarVersion::from_i64(-1), None);
    }

    #[cfg(feature = "docstrings")]
    #[test]
    fn test_docstring() {
        let (ar_packages_type, _) = ElementType::ROOT
            .find_sub_element(ElementName::ArPackages, u32::MAX)
            .unwrap();
        let docstring = ar_packages_type.docstring();
        assert_eq!(docstring, "This is the top level package in an AUTOSAR model.");
    }
}
