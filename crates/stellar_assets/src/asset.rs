use fent_ecs::prelude::*;

pub type AssetError = Box<dyn std::error::Error + Send + Sync>;

pub enum Prepare<A: Asset> {
    Ready(A),
    Retry(A::Source),
    Failed(AssetError),
}

pub trait Asset: Send + Sync + Sized + 'static {
    type Source: Send + Sync + 'static;
    type Param: SystemParam + 'static;

    fn extensions() -> &'static [&'static str] {
        &[]
    }

    fn decode(_bytes: &[u8]) -> Result<Self::Source, AssetError> {
        Err(format!(
            "{} cannot be loaded from a file",
            std::any::type_name::<Self>()
        )
        .into())
    }

    fn prepare(
        source: Self::Source,
        param: &mut <Self::Param as SystemParam>::Item<'_>,
    ) -> Prepare<Self>;
}
