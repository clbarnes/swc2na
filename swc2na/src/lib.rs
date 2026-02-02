use std::{
    collections::{HashMap, HashSet},
    io::BufRead,
};

pub use arrow;
pub use swc_neuron::{AnyStructure, SwcSample};
use swc_neuron::{Header, StructureIdentifier, SwcNeuron};
use typed_arrow::prelude::*;
mod unit;
pub use unit::Unit;
mod error;
pub use error::{Error, Result};

pub const NA_VERSION: &str = "0.2";
pub const EXT_VERSION: &str = "0.1";
pub const EXT_NAME: &str = "net.clbarnes.swc";

pub fn prefixed_name(name: &str) -> String {
    format!("{EXT_NAME}:{name}")
}

/// Representation of a row in the neurarrow skeleton table.
#[derive(Debug, Clone, Copy, Record)]
pub struct SkeletonRecord {
    pub fragment_id: u64,
    pub sample_id: u64,
    #[record(name = "net.clbarnes.swc:type_id")]
    pub type_id: i64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub radius: Option<f64>,
    pub parent_id: Option<u64>,
}

/// Neurarrow skeleton table builder.
pub struct Builder<S: StructureIdentifier> {
    context: String,
    neurarrow_version: String,
    space: Option<String>,
    unit: Unit,
    builder: SkeletonRecordBuilders,
    fragment_headers: HashMap<u64, Option<String>>,
    used_samples: HashSet<u64>,
    next_id: Option<u64>,
    sort_type: Option<SortType>,
    _structure: std::marker::PhantomData<S>,
}

impl<S: StructureIdentifier> std::fmt::Debug for Builder<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Builder")
            .field("context", &self.context)
            .field("neurarrow_version", &self.neurarrow_version)
            .field("space", &self.space)
            .field("unit", &self.unit)
            .finish()
    }
}

/// Sorting options for SWC rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortType {
    /// Sort by sample ID.
    Index,
    /// Sort topologically, depth-first.
    DepthFirst,
}

impl<S: StructureIdentifier + 'static> Builder<S> {
    ///
    /// `topo_sort` overrides `index_sort`.
    pub fn new(context: String, unit: Unit, reindex: bool, sort_type: Option<SortType>) -> Self {
        Self {
            context,
            neurarrow_version: NA_VERSION.to_string(),
            space: None,
            unit,
            fragment_headers: HashMap::new(),
            builder: <SkeletonRecord as BuildRows>::new_builders(1024),
            used_samples: HashSet::new(),
            next_id: if reindex { Some(1) } else { None },
            sort_type,
            _structure: std::marker::PhantomData,
        }
    }

    pub fn add_swc<H: Header>(
        &mut self,
        fragment_id: u64,
        mut swc: SwcNeuron<S, H>,
    ) -> crate::Result<usize> {
        match self.sort_type {
            Some(SortType::DepthFirst) => {
                swc = swc.sort_topo(false)?;
            }
            Some(SortType::Index) => {
                swc = swc.sort_index();
            }
            None => {}
        }
        if let Some(next_id) = &mut self.next_id {
            swc = swc.reindex_from(*next_id)?;
            *next_id += swc.samples.len() as u64;
        }

        self.add_header(fragment_id, swc.header.as_ref())?;

        let mut count = 0;
        for sample in swc.samples.iter() {
            self.add_sample(fragment_id, sample)?;
            count += 1;
        }
        Ok(count)
    }

    fn add_header<H: Header>(&mut self, fragment_id: u64, header: Option<&H>) -> crate::Result<()> {
        if self
            .fragment_headers
            .insert(fragment_id, header.map(|h| h.to_string()))
            .is_some()
        {
            return Err(Error::DuplicateFragment(fragment_id));
        }
        Ok(())
    }

    fn add_sample(&mut self, fragment_id: u64, sample: &SwcSample<S>) -> crate::Result<()> {
        if !self.used_samples.insert(sample.sample_id) {
            return Err(Error::DuplicateSample(sample.sample_id));
        }
        let type_id = std::convert::Into::<isize>::into(sample.structure) as i64;
        self.builder.append_row(SkeletonRecord {
            fragment_id,
            sample_id: sample.sample_id,
            type_id,
            x: sample.x,
            y: sample.y,
            z: sample.z,
            radius: {
                let r = sample.radius;
                if r.is_sign_negative() || r.is_nan() || r.is_infinite() {
                    None
                } else {
                    Some(r)
                }
            },
            parent_id: sample.parent_id,
        });
        Ok(())
    }

    pub fn read_swc<R: BufRead>(&mut self, fragment_id: u64, reader: R) -> crate::Result<usize> {
        let n = SwcNeuron::<S, String>::from_reader(reader)?;
        self.add_swc(fragment_id, n)
    }

    pub fn finish(self) -> arrow::record_batch::RecordBatch {
        let mut rb = self.builder.finish().into_record_batch();
        let meta = rb.schema_metadata_mut();
        meta.insert("version".to_string(), self.neurarrow_version);
        meta.insert("context".to_string(), self.context);
        meta.insert("unit".to_string(), self.unit.to_string());
        meta.insert(prefixed_name("version"), EXT_VERSION.to_string());
        if let Some(space) = self.space {
            meta.insert("space".into(), space);
        }

        for (fragment_id, header) in self
            .fragment_headers
            .into_iter()
            .filter_map(|(k, v)| Some((k, v?)))
        {
            let key = format!("{EXT_NAME}:header:{fragment_id}");
            meta.insert(key, header);
        }

        for var in S::known_variants() {
            let key = format!(
                "{EXT_NAME}:type:{}",
                std::convert::Into::<isize>::into(*var)
            );
            meta.insert(key, var.as_str().unwrap().into());
        }

        rb
    }
}
