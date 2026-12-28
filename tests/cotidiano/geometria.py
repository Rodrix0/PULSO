"""Se ejecuta solo en la instancia de ensayo con --factory-startup."""
import bpy
import bmesh
import mmap
import os
import struct
import time
import ctypes

pipe=mmap.mmap(-1,64,tagname=os.environ["PULSO_BANCO"])
cfg=bpy.context.preferences
cfg.filepaths.use_auto_save_temporary_files=False
cfg.view.show_splash=False
start=time.perf_counter()
count=0

def measure():
    global count
    # El trabajo usa mallas en memoria, sin escribir en la escena ni en archivos.
    if pipe[0]==2 or time.perf_counter()-start>2100:
        bpy.ops.wm.quit_blender()
        return None
    pipe[1]=1
    if not pipe[0]:
        return .05
    for _ in range(2):
        mesh=bmesh.new()
        try:
            bmesh.ops.create_grid(mesh,x_segments=90,y_segments=90,size=2.)
            bmesh.ops.triangulate(mesh,faces=list(mesh.faces))
            mesh.normal_update()
            assert len(mesh.faces)==16200
            count+=1
        finally:
            mesh.free()
    struct.pack_into('Q',pipe,8,count)
    return .001

bpy.app.timers.register(measure,first_interval=.6)
