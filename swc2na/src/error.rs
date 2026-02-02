pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    SwcSample(#[from] swc_neuron::SampleParseError),
    #[error(transparent)]
    SwcParse(#[from] swc_neuron::SwcParseError),
    #[error(transparent)]
    SwcMissingSample(#[from] swc_neuron::MissingSampleError),
    #[error(transparent)]
    SwcInconsistent(#[from] swc_neuron::InconsistentNeuronError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("Fragment {0} has already been added")]
    DuplicateFragment(u64),
    #[error("Sample {0} has already been added")]
    DuplicateSample(u64),
    #[error("Invalid unit string: {0}")]
    InvalidUnitString(String),
}
