use std::any::TypeId;

use bevy::{
    asset::{AssetPath, AssetPlugin, LoadFromPath, UntypedHandle},
    prelude::*,
};
use kisya_edbt::{BehaviourPlugins, prelude::*};
use serde::de::DeserializeSeed;

#[test]
fn built_in_nodes_survive_serde() {
    // Node registration round-trips every node through the tree asset
    // serializer in debug builds, so building the app is the whole test.
    App::new().add_plugins((MinimalPlugins, AssetPlugin::default(), BehaviourPlugins));
}

#[test]
fn subtree_source_is_an_asset_path() {
    struct RecordLoad(Vec<AssetPath<'static>>);

    impl LoadFromPath for RecordLoad {
        fn load_from_path_erased(
            &mut self,
            type_id: TypeId,
            path: AssetPath<'static>,
        ) -> UntypedHandle {
            self.0.push(path);
            UntypedHandle::Uuid { type_id, uuid: AssetId::<()>::DEFAULT_UUID }
        }
    }

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), BehaviourPlugins));
    let registry = app.world().resource::<AppTypeRegistry>().0.clone();

    let ron = r#"(root: { "SubtreeNode": (source: Path("trees/inner.ron")) })"#;
    let mut deserializer = ron::de::Deserializer::from_str(ron).unwrap();
    let mut loads = RecordLoad(Vec::new());
    BehaviourTreeDeserializer::new(&registry, &mut loads).deserialize(&mut deserializer).unwrap();
    assert_eq!(loads.0, [AssetPath::from("trees/inner.ron")], "the subtree is loaded by path");
}
