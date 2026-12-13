use fent_ecs::prelude::*;

pub struct StaticParam<'w, P: SystemParam + 'static>(P::Item<'w>);

impl<P: SystemParam + 'static> SystemParam for StaticParam<'_, P> {
    type State = P::State;
    type Item<'w> = StaticParam<'w, P>;

    fn init_state(world: &mut World, meta: &mut SystemMeta) -> Self::State {
        P::init_state(world, meta)
    }

    fn access(state: &Self::State, access: &mut Access) -> Result<(), AccessError> {
        P::access(state, access)
    }

    unsafe fn get_param<'w>(
        state: &'w mut Self::State,
        meta: &SystemMeta,
        world: UnsafeWorldCell<'w>,
        this_run: Tick,
    ) -> Self::Item<'w> {
        StaticParam(unsafe { P::get_param(state, meta, world, this_run) })
    }

    fn apply(state: &mut Self::State, world: &mut World) {
        P::apply(state, world)
    }
}

impl<'w, P: SystemParam + 'static> std::ops::Deref for StaticParam<'w, P> {
    type Target = P::Item<'w>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl<'w, P: SystemParam + 'static> std::ops::DerefMut for StaticParam<'w, P> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
