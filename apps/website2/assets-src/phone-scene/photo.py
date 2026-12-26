import bpy, math, sys, random
from mathutils import noise, Vector
a = sys.argv[sys.argv.index('--')+1:]
W,H,SPP,OUT = int(a[0]),int(a[1]),int(a[2]),a[3]
bpy.ops.wm.read_factory_settings(use_empty=True)
S = bpy.context.scene
bpy.ops.preferences.addon_enable(module='cycles')
S.render.engine='CYCLES'; S.cycles.samples=SPP; S.cycles.use_denoising=True; S.cycles.device='CPU'
S.render.resolution_x=W; S.render.resolution_y=H; S.render.image_settings.file_format='PNG'
S.view_settings.view_transform='AgX'; S.view_settings.look='AgX - Punchy'; S.view_settings.exposure=float(a[4]) if len(a)>4 else 0
SUN_EL=math.radians(4.6)

w=bpy.data.worlds.new('w'); S.world=w; w.use_nodes=True; nt=w.node_tree; n=nt.nodes; l=nt.links; n.clear()
def N(t,**k):
    x=n.new(t)
    for q,v in k.items(): setattr(x,q,v)
    return x
sky=N('ShaderNodeTexSky'); sky.sky_type='MULTIPLE_SCATTERING'; sky.sun_elevation=SUN_EL; sky.sun_rotation=math.radians(float(a[7])); sky.sun_disc=True; sky.sun_size=math.radians(1.5); sky.sun_intensity=.25
for k,v in (('altitude',50),('air_density',1.6),('aerosol_density',2.6),('dust_density',2.6),('ozone_density',3.0)):
    if hasattr(sky,k): setattr(sky,k,v)
tc=N('ShaderNodeTexCoord'); sep=N('ShaderNodeSeparateXYZ'); l.new(tc.outputs['Generated'],sep.inputs[0])
zc=N('ShaderNodeMath',operation='ADD'); zc.inputs[1].default_value=.09; l.new(sep.outputs['Z'],zc.inputs[0])
dx=N('ShaderNodeMath',operation='DIVIDE'); dy=N('ShaderNodeMath',operation='DIVIDE')
l.new(sep.outputs['X'],dx.inputs[0]); l.new(zc.outputs[0],dx.inputs[1]); l.new(sep.outputs['Y'],dy.inputs[0]); l.new(zc.outputs[0],dy.inputs[1])
cmb=N('ShaderNodeCombineXYZ'); l.new(dx.outputs[0],cmb.inputs[0]); l.new(dy.outputs[0],cmb.inputs[1])
mp=N('ShaderNodeMapping'); mp.inputs['Scale'].default_value=(.55,1.25,1); mp.inputs['Rotation'].default_value=(0,0,.35); l.new(cmb.outputs[0],mp.inputs[0])
cl=N('ShaderNodeTexNoise'); cl.inputs['Scale'].default_value=1.15; cl.inputs['Detail'].default_value=11; cl.inputs['Roughness'].default_value=.6; cl.inputs['Distortion'].default_value=.55; l.new(mp.outputs[0],cl.inputs[0])
ramp=N('ShaderNodeValToRGB'); ramp.color_ramp.elements[0].position=.47; ramp.color_ramp.elements[1].position=.72; l.new(cl.outputs[0],ramp.inputs[0])
hor=N('ShaderNodeMapRange'); hor.inputs['From Min'].default_value=.015; hor.inputs['From Max'].default_value=.12; l.new(sep.outputs['Z'],hor.inputs[0])
m=N('ShaderNodeMath',operation='MULTIPLY'); l.new(ramp.outputs[0],m.inputs[0]); l.new(hor.outputs[0],m.inputs[1])
cr=N('ShaderNodeValToRGB'); e=cr.color_ramp.elements; e[0].position=.03; e[0].color=(1.0,.30,.10,1); e[1].position=.62; e[1].color=(.30,.16,.27,1); q=e.new(.26); q.color=(.95,.22,.17,1); l.new(sep.outputs['Z'],cr.inputs[0])
bgc=N('ShaderNodeBackground'); bgc.inputs[1].default_value=float(a[6]) if len(a)>6 else 6; l.new(cr.outputs[0],bgc.inputs[0])
bg=N('ShaderNodeBackground'); bg.inputs[1].default_value=1; l.new(sky.outputs[0],bg.inputs[0])
mx=N('ShaderNodeMixShader'); l.new(m.outputs[0],mx.inputs[0]); l.new(bg.outputs[0],mx.inputs[1]); l.new(bgc.outputs[0],mx.inputs[2])
o=N('ShaderNodeOutputWorld'); l.new(mx.outputs[0],o.inputs[0])

def mat(name): 
    x=bpy.data.materials.new(name); x.use_nodes=True; return x
bpy.ops.mesh.primitive_plane_add(); sea=bpy.context.object
om=sea.modifiers.new('o','OCEAN'); om.geometry_mode='GENERATE'; om.repeat_x=14; om.repeat_y=26; om.resolution=13; om.spatial_size=60; om.size=1; om.wave_scale=.55; om.wind_velocity=7; om.choppiness=1.1; om.wave_scale_min=.02; om.wave_alignment=.35; om.wave_direction=1.4; om.random_seed=4; om.time=3
sea.location=(-390,10,0)
mm=mat('sea'); b=mm.node_tree.nodes['Principled BSDF']; b.inputs['Base Color'].default_value=(.006,.014,.024,1); b.inputs['Roughness'].default_value=.09; b.inputs['IOR'].default_value=1.33; sea.data.materials.append(mm)
for p in sea.data.polygons: p.use_smooth=True

def ridge(y,x0,x1,height,seed,haze,base=0,nx=520,ny=90,depth=520,shape=None):
    v=[];f=[]
    for j in range(ny):
        for i in range(nx):
            u=i/(nx-1); t=j/(ny-1); x=x0+(x1-x0)*u; yy=y+depth*t
            p=Vector((x/420+seed,yy/420,seed*.7))
            r=noise.ridged_multi_fractal(p,.95,2.05,8,1.0,2.0)
            env=math.sin(math.pi*min(1,t*1.02))**.75
            sh=shape(u) if shape else 1
            z=height*(.12+.42*r)*env*sh + 6*noise.noise(p*26)*env
            v.append((x,yy,z+base-3))
    for j in range(ny-1):
        for i in range(nx-1):
            k=j*nx+i; f.append((k,k+1,k+nx+1,k+nx))
    me=bpy.data.meshes.new('r'); me.from_pydata(v,[],f); ob=bpy.data.objects.new('r',me); S.collection.objects.link(ob)
    for p in me.polygons: p.use_smooth=True
    mt=mat('r%s'%seed); t=mt.node_tree; bs=t.nodes['Principled BSDF']; bs.inputs['Base Color'].default_value=(.035,.03,.035,1); bs.inputs['Roughness'].default_value=.95
    em=t.nodes.new('ShaderNodeEmission'); em.inputs[0].default_value=haze[:3]+(1,); em.inputs[1].default_value=haze[4]
    mi=t.nodes.new('ShaderNodeMixShader')
    g=t.nodes.new('ShaderNodeNewGeometry'); s=t.nodes.new('ShaderNodeSeparateXYZ'); t.links.new(g.outputs['Position'],s.inputs[0])
    mr=t.nodes.new('ShaderNodeMapRange'); mr.inputs['From Min'].default_value=0; mr.inputs['From Max'].default_value=height*.8; mr.inputs['To Min'].default_value=min(1,haze[3]+.28); mr.inputs['To Max'].default_value=haze[3]; t.links.new(s.outputs['Z'],mr.inputs[0]); t.links.new(mr.outputs[0],mi.inputs[0])
    t.links.new(bs.outputs[0],mi.inputs[1]); t.links.new(em.outputs[0],mi.inputs[2]); t.links.new(mi.outputs[0],t.nodes['Material Output'].inputs[0]); me.materials.append(mt)
K=float(a[5]) if len(a)>5 else 1
ridge(5200,-3600,3600,1150,3.1,(1.0,.42,.26,.80,1.9*K),shape=lambda u:.35+.75*abs(u-.47)**.7)
ridge(3300,-2500,120,1750,7.7,(.86,.27,.24,.58,1.15*K),shape=lambda u:(1-u)**.8)
ridge(2600,40,2100,1350,12.4,(.62,.18,.22,.42,.85*K),shape=lambda u:u**.75)
ridge(1250,-1150,-60,520,18.2,(.28,.08,.13,.2,.5*K),shape=lambda u:(1-u)**1.05)
cam=bpy.data.cameras.new('c'); co=bpy.data.objects.new('c',cam); S.collection.objects.link(co); S.camera=co
co.location=(0,-8,5.2); co.rotation_euler=(math.radians(94.2),0,math.radians(1.5)); cam.sensor_fit='VERTICAL'; cam.sensor_height=36; cam.lens=40; cam.clip_end=20000
S.render.filepath=OUT; bpy.ops.render.render(write_still=True)
