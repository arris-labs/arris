import gzip,sys,math,resource,pathlib,hashlib,dataclasses
import arris,arris._arris
from arris_gym.sandbox import _step as s
print(arris._arris.__file__,s.__file__,flush=True)
print([line for line in open("/proc/self/status") if "VmSize" in line])
resource.setrlimit(resource.RLIMIT_AS,(512*1024**2,512*1024**2))
p=pathlib.Path(sys.argv[1])
print(p.name,hashlib.sha256(p.read_bytes()).hexdigest())
parts=[]
original=s._checked_measures
def checked(m,b,subject):
 a=original(m,b,subject)
 print(subject,'unchecked',len(m.check(b,'full').unchecked))
 if subject!='the combined STEP body':
  parts.append(a)
  return a
 exp=s._expected_measures(parts)
 n=arris.Model()
 r=n.read_body(m.write_body(b)).body
 q=original(n,r,'native')
 print('native unchecked',len(n.check(r,'full').unchecked),'same',q==a)
 for name,v in [('expected',exp),('live',a),('native',q)]:
  print(name,v.volume,v.area,v.centroid,v.solids,v.shells,s.preservation_failure(exp,v))
 print('delta',a.volume-exp.volume,a.area-exp.area,[x-y for x,y in zip(a.centroid,exp.centroid)])
 print('ratios',[(x-y)/(1e-12*max(abs(x),abs(y),1)) for x,y in zip((a.volume,a.area,*a.centroid),(exp.volume,exp.area,*exp.centroid))])
 print("bounds same", a.bounds==exp.bounds, "bounds within",all(math.isclose(x,y,rel_tol=1e-12,abs_tol=1e-12) for u,v in zip(a.bounds,exp.bounds) for x,y in zip(u,v)))
 return a
s._checked_measures=checked
f=s.classify(gzip.decompress(p.read_bytes()).decode())
print(f.status,f.message)
