//! `serde::Serialize` for [`Scene`] and [`SceneItem`]: paths are written as SVG
//! path data at 3 decimals so golden JSON is portable.

use alloc::string::String;

use kurbo::Vec2;
use serde::ser::{Serialize, SerializeStruct, Serializer};

use crate::{Scene, SceneItem, write_path_data};

impl Serialize for SceneItem {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut d = String::new();
        write_path_data(&mut d, &self.path, Vec2::ZERO, 3);
        let mut st = s.serialize_struct("SceneItem", 5)?;
        st.serialize_field("role", &self.role)?;
        st.serialize_field("layer", &self.layer)?;
        st.serialize_field("prov", &self.prov)?;
        st.serialize_field("z", &self.z)?;
        st.serialize_field("d", &d)?;
        st.end()
    }
}

impl Serialize for Scene {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let reduced = self.detail != crate::ScreenDetail::Full;
        let mut st = s.serialize_struct("Scene", 18 + usize::from(reduced))?;
        // Full Scene JSON remains byte-for-byte compatible with existing goldens.
        if reduced {
            st.serialize_field("detail", &self.detail)?;
        }
        st.serialize_field("bounds", &self.bounds)?;
        st.serialize_field("frame", &self.frame)?;
        st.serialize_field("purpose", &self.purpose)?;
        st.serialize_field("mode", &self.mode)?;
        st.serialize_field("items", &self.items)?;
        st.serialize_field("strands", &self.strands)?;
        st.serialize_field("crossings", &self.crossings)?;
        st.serialize_field("regions", &self.regions)?;
        st.serialize_field("construction", &self.construction)?;
        st.serialize_field("summary", &self.summary)?;
        st.serialize_field("width_mm", &self.width_mm)?;
        st.serialize_field("gap_mm", &self.gap_mm)?;
        st.serialize_field("outline_mm", &self.outline_mm)?;
        st.serialize_field("bridges", &self.bridges)?;
        st.serialize_field("islands", &self.islands)?;
        st.serialize_field("lift", &self.lift)?;
        st.serialize_field("warnings", &self.warnings)?;
        st.serialize_field("ends", &self.ends)?;
        st.end()
    }
}
