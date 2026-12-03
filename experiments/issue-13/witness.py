import re, sys
from itertools import product
from pathlib import Path

text = Path(sys.argv[1]).read_text(encoding='utf-8')
blocks = re.findall(r'<!-- FIXTURE:START -->\s*```lino\n(.*?)\n```\s*<!-- FIXTURE:END -->', text, re.S)
p = {}
for line in '\n'.join(blocks).splitlines():
    if not line.strip():
        continue
    name, rest = line.split(':', 1)
    a, b = rest.split()
    assert name not in p, ('duplicate declaration', name)
    p[name] = (a, b)
assert all(a in p and b in p for a, b in p.values())
assert len(set(p.values())) == len(p), 'duplicate pole pair in fixture'
N = len(p)

# Names are used here only for selecting test inputs and expected answers.
def canonical(net, x, mirror=False):
    queue, ids, rows = [x], {x: 0}, []
    for node in queue:
        a, b = net[node][::-1] if mirror else net[node]
        for k in (a, b):
            if k not in ids:
                ids[k] = len(queue)
                queue.append(k)
        rows.append((ids[a], ids[b]))
    return tuple(rows)

def frame(net, marker, body):
    a, b = net[marker]
    if a == marker and b == body and b != marker:
        return False
    if b == marker and a == body and a != marker:
        return True
    raise ValueError('invalid orientation marker')

base = ['root', 'first-form', 'second-form', 'forward-link', 'reverse-link']
assert len({canonical(p,x) for x in base}) == 5
assert len({canonical(p,x) for x in p}) == N
print('F01 PASS: five root forms; all fixture declarations structurally distinct')
rename = {x: f'id-{i}' for i, x in enumerate(reversed(list(p)))}
renamed = {rename[x]: tuple(rename[y] for y in p[x]) for x in reversed(list(p))}
assert all(canonical(p,x) == canonical(renamed,rename[x]) for x in p)
print('F02 PASS: rename and declaration order')
a = frame(p,'context-direct','forward-link')
b = frame(p,'context-mirror','forward-link')
assert not a and b
assert canonical(p,'first-form',a) == canonical(p,'second-form',b)
assert canonical(p,'forward-link',a) == canonical(p,'forward-link',b)
assert canonical(p,'reverse-link',a) == canonical(p,'reverse-link',b)
print('F03 PASS: opposite local frames')
mirrored = {x: ab[::-1] for x,ab in p.items()}
c = frame(mirrored,'context-direct','forward-link')
assert all(canonical(p,x,a) == canonical(mirrored,x,c) for x in p)
print('F04 PASS: simultaneous mirror covariance of structural reading')
for bad in ['root','forward-link']:
    try:
        frame(p,bad,'forward-link')
    except ValueError:
        pass
    else:
        raise AssertionError('invalid marker accepted')
print('F05 PASS: reject 11 and 00 markers')
# A one-block partition is stable under unobserved, total two-pole transitions.
classes = {x: 0 for x in p}
assert len({tuple(classes[y] for y in p[x]) for x in p}) == 1
print('F06 PASS: naked bisimulation collapse witness')
extra = {**p, 'extra-root': ('extra-root','extra-root')}
assert 'root' != 'extra-root' and canonical(extra,'root') == canonical(extra,'extra-root')
print('F07 PASS: distinct occurrences, equal structural form')

# Intern only ordinary two-pole links. The actual interpreter never dispatches
# on user-facing category names. The structural recipes select bootstrap tags.
class Machine:
    def __init__(self, net, root, context, body):
        self.p = dict(net)
        self.idx = {ab:x for x,ab in self.p.items()}
        self.root, self.context = root, context
        self.mirror = frame(net,context,body)
        def local(x):
            ab = self.p[x]
            return ab[::-1] if self.mirror else ab
        roots = [x for x in self.p if local(x)==(x,root) and x!=root]
        assert len(roots)==1
        o = roots[0]
        roots = [x for x in self.p if local(x)==(root,x) and x!=root]
        assert len(roots)==1
        c = roots[0]
        L = self.D(o,c)
        # Profile-specific structural recipes, independent of labels.
        chain = [L]
        for _ in range(15):
            chain.append(self.D(root,chain[-1]))
        self.meaning_role, self.binding, self.member, self.subtype = chain[1:5]
        self.declares = chain[5]
        self.literal, self.variable, self.pair, self.rule = chain[12:16]
        self.facts = set()
        self.rules = set()
    def poles(self,x):
        ab = self.p[x]
        return ab[::-1] if self.mirror else ab
    def D(self,a,b):
        ab=(b,a) if self.mirror else (a,b)
        if ab not in self.idx:
            x=('generated',len(self.p))
            self.idx[ab]=x
            self.p[x]=ab
        return self.idx[ab]
    def admit(self,entry):
        k, payload=self.poles(entry)
        assert k==self.context
        tag,_=self.poles(payload)
        (self.rules if tag==self.rule else self.facts).add(payload)
    def load_input(self,entry):
        k,seq=self.poles(entry)
        assert k==self.context
        for item in self.sequence(seq): self.admit(item)
    def meaning(self,x):
        out=set()
        for f in self.facts:
            r,payload=self.poles(f)
            if r==self.binding:
                a,b=self.poles(payload)
                if a==x: out.add(b)
        return out
    def sequence(self,x):
        result,seen=[],set()
        while x!=self.root:
            assert x not in seen,'cyclic rule list'
            seen.add(x)
            a,x=self.poles(x)
            assert a!=self.root
            result.append(a)
        return result
    def decode(self,t,active=frozenset()):
        if t in active: raise ValueError('cyclic pattern')
        tag,payload=self.poles(t)
        if tag==self.literal: return ('lit',payload)
        if tag==self.variable: return ('var',payload)
        if tag==self.pair:
            a,b=self.poles(payload)
            active=active|{t}
            return ('pair',self.decode(a,active),self.decode(b,active))
        raise ValueError('invalid pattern')
    def match(self,pat,x,env):
        kind,*args=pat
        if kind=='lit': return env if args[0]==x else None
        if kind=='var':
            v=args[0]
            if v in env: return env if env[v]==x else None
            return {**env,v:x}
        a,b=self.poles(x)
        env=self.match(args[0],a,env)
        return None if env is None else self.match(args[1],b,env)
    def instantiate(self,pat,env):
        kind,*args=pat
        if kind=='lit': return args[0]
        if kind=='var': return env[args[0]]
        return self.D(self.instantiate(args[0],env),self.instantiate(args[1],env))
    def vars(self,pat):
        if pat[0]=='var': return {pat[1]}
        if pat[0]=='lit': return set()
        return self.vars(pat[1])|self.vars(pat[2])
    def step(self):
        snap=set(self.facts)
        additions=set()
        for rule in self.rules:
            tag,body=self.poles(rule)
            assert tag==self.rule
            a,b=self.poles(body)
            prem=[self.decode(x) for x in self.sequence(a)]
            out=[self.decode(x) for x in self.sequence(b)]
            bound=set().union(*(self.vars(x) for x in prem))
            if not all(self.vars(x)<=bound for x in out):
                raise ValueError('unbound output variable')
            envs=[{}]
            for pat in prem:
                envs=[e for env,x in product(envs,snap)
                      if (e:=self.match(pat,x,env)) is not None]
            for env,pat in product(envs,out):
                additions.add(self.instantiate(pat,env))
        self.facts |= additions
        return additions-snap

# Only the selected root, context, body, and package are launch inputs.
# All admitted entries are then decoded from the duplet list itself.
def run_fixture(net, f=lambda x:x):
    m=Machine(net,f('root'),f('context-direct'),f('forward-link'))
    m.load_input(f('input-package'))
    return m
m=run_fixture(p)
for x,y in [('root','root'),('first-form','meaning-start'),
            ('second-form','meaning-end'),('forward-link','link-meaning'),
            ('reverse-link','inverse-link-meaning')]:
    assert m.meaning(x)=={y}
print('M01 PASS: explicit root and role bindings')
m.facts.remove('link-binding')
assert m.meaning('forward-link')==set() and 'link-binding' in m.p
print('M02 PASS: stored but not admitted binding has no authority')
m=run_fixture(p)
expected={m.D(m.member,m.D('object-x',x)) for x in ['parent-a','parent-b']}
assert m.step()==expected and not m.step()
print('T01 PASS: two inherited types; second step adds nothing')
m=run_fixture(p); m.rules.clear(); assert not m.step()
print('T02 PASS: stored but not admitted rule is inert')
m=run_fixture(renamed,rename.__getitem__)
expected={m.D(m.member,m.D(rename['object-x'],rename[x])) for x in ['parent-a','parent-b']}
assert m.meaning(rename['root'])=={rename['root']} and m.step()==expected
print('M03 PASS: renamed network executes the same structural rule')
m=run_fixture(mirrored)
expected={m.D(m.member,m.D('object-x',x)) for x in ['parent-a','parent-b']}
assert m.step()==expected and m.meaning('forward-link')=={'link-meaning'}
print('F04b PASS: simultaneous mirror of fixture executes identically')
print(f'FIXTURE: {N} named duplets; 13 bounded checks PASS')
