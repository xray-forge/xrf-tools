"""Application template of Blender for the glTF models of XRF: File > New > XRF.

A new file starts empty, at the frame rate of the clips, and exports a model with references to its textures.
"""

import bpy
from bpy.app.handlers import persistent

# Keys a second of a clip set that does not say otherwise.
FRAME_RATE = 30
# Name the glTF exporter keeps the settings of a scene by.
EXPORT_SETTINGS = "glTF2ExportSettings"


@persistent
def set_up_scenes(_file):
    # The camera, the light and the cube, which an export would write into the model.
    for item in list(bpy.data.objects):
        bpy.data.objects.remove(item)

    for scene in bpy.data.scenes:
        scene.render.fps = FRAME_RATE
        scene.render.fps_base = 1.0
        # A clip starts at frame 0, not at Blender's 1.
        scene.frame_start = 0
        scene.frame_current = 0
        # Without it a .glb takes a copy of every texture it shows.
        scene[EXPORT_SETTINGS] = {"export_keep_originals": True}


def register():
    bpy.app.handlers.load_factory_startup_post.append(set_up_scenes)


def unregister():
    bpy.app.handlers.load_factory_startup_post.remove(set_up_scenes)
