"""Regenerate the embedded, deliberately small Luk completion model with NumPy."""
import numpy as np, json, pathlib
corpus = [
"how to print | print ( value )", "how to show text | bolo ( naam )",
"kaise dikhaye | dikha ( naam )", "say hello | bolo - Namaste",
"say hello in hindi | bolo - Namaste duniya", "greet the world | print ( message )",
"create a list | items = [ 1 , 2 , 3 ]","make a list | items = [ 1 , 2 , 3 ]",
"create an array | array marks = [ 1 , 2 , 3 ]",
"create a queue | tasks = queue ( )","create a stack | history = stack ( )",
"create a linked list | line = linkedlist ( )", "create a map | data = map ( )",
"how to repeat | repeat 3 times : say - Hello", "repeat in hindi | 3 baar : bolo - Namaste",
"sort a list | items . sort ( )","sum a list | print ( sum ( items ) )",
"print the first item | print ( items [ 0 ] )","print the last item | print ( items [ -1 ] )",
"declare an integer | int count = 0", "declare a constant | const limit = 10",
"ask a question | answer = ask ( bot , question )","create an agent | bot = agent ( 'demo' , 'Tutor' )",
"how to import | import \"maths.luk\"","hello | Namaste !", "what is luk | Luk is a programming language .",
"luk kya hai | Luk ek programming language hai .","what is an array | An array has a fixed length .",
"what is a stack | Last in first out .","what is a queue | First in first out .",
"how to loop | for i in range ( 5 ) : print ( i )","how to add | print ( 2 + 3 )",
]
vocab=['<end>']+sorted(set(' '.join(corpus).split()))
rows=[]
for line in corpus:
 w=line.split()+['<end>']
 for j in range(w.index('|')+1,len(w)):rows.append(([vocab.index(s) for s in w[:j]],vocab.index(w[j])))
D=48; L=max(len(r) for r,y in rows); N=len(rows)
idx=np.zeros((N,L),int);mask=np.zeros((N,L),bool)
for i,(r,y) in enumerate(rows):idx[i,-len(r):]=r;mask[i,-len(r):]=1
y=np.array([y for _,y in rows])
np.random.seed(404)
def init(a,b):return np.random.randn(a,b).astype('f')*.13
P=[init(len(vocab),D),init(L,D),init(D,D),init(D,D),init(D,D),init(D,D*2),init(D*2,len(vocab))]
M=[0]*len(P);V=M.copy()
def soft(x):
 z=np.exp(x-x.max(-1,keepdims=True));return z/z.sum(-1,keepdims=True)
for step in range(1,451):
 E,pos,Q,K,A,B,C=P
 x=E[idx]+pos
 q=x[:,-1]@Q;k=x@K;v=x@A
 att=soft(np.where(mask,(q[:,None]*k).sum(-1)/D**.5,-1e5))
 h=(att[:,:,None]*v).sum(1)+x[:,-1]
 z=np.tanh(h@B);p=soft(z@C)
 if step%25==0 and (p.argmax(-1)==y).all() and p.max(-1).min()>.995:break
 dp=p.copy();dp[np.arange(N),y]-=1;dp/=N
 dz=(dp@C.T)*(1-z*z);dh=dz@B.T
 dv=dh[:,None]*att[:,:,None]
 da=(v*dh[:,None]).sum(-1);ds=att*(da-(da*att).sum(1,keepdims=True))/D**.5
 dk=ds[:,:,None]*q[:,None];dq=(ds[:,:,None]*k).sum(1)
 dx=dk@K.T+dv@A.T;dx[:,-1]+=dh+dq@Q.T
 de=np.zeros_like(E);np.add.at(de,idx,dx)
 grads=[de,dx.sum(0),x[:,-1].T@dq,(x.transpose(0,2,1)@dk).sum(0),(x.transpose(0,2,1)@dv).sum(0),h.T@dz,z.T@dp]
 for j,g in enumerate(grads):
  M[j]=.9*M[j]+.1*g;V[j]=.999*V[j]+.001*g*g
  P[j]-=.009*(M[j]/(1-.9**step))/(np.sqrt(V[j]/(1-.999**step))+1e-8)
print('examples, steps, next-token accuracy, parameters:',N,step,(p.argmax(-1)==y).mean(),sum(a.size for a in P))
assert (p.argmax(-1)==y).all()
base=pathlib.Path(__file__).resolve().parent
(base/'vocab.json').write_text(json.dumps(vocab))
(base/'tiny.bin').write_bytes(b''.join(a.astype('<f4').tobytes() for a in P))
