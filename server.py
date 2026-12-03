"""Local JSON bridge to the dependency-free Rust accounting engine."""
import json, os, re, subprocess
from datetime import datetime
from pathlib import Path
from http.server import ThreadingHTTPServer, BaseHTTPRequestHandler
ROOT=Path(__file__).resolve().parent
ID=re.compile(r'^[A-Za-z0-9_-]{1,64}$')
def ident(x):
    if not isinstance(x,str) or not ID.fullmatch(x): raise ValueError('IDs use 1–64 letters, digits, hyphens or underscores')
    return x
def integer(x,maximum=1_000_000_000_000):
    if type(x) is not int or not 0<=x<=maximum: raise ValueError('Expected a non-negative bounded integer')
    return x
def epoch(x):
    if not isinstance(x,str): raise ValueError('Timestamp must be text')
    d=datetime.fromisoformat(x.replace('Z','+00:00'))
    if d.tzinfo is None: raise ValueError('Timestamp requires a timezone')
    return integer(int(d.timestamp()))
def normalize(b):
    if not isinstance(b,dict) or set(b)!={'asOf','overheadMicros','tasks','events'}: raise ValueError('Expected asOf, overheadMicros, tasks and events only')
    if not isinstance(b['tasks'],list) or not 1<=len(b['tasks'])<=1000: raise ValueError('Provide 1–1000 tasks')
    if not isinstance(b['events'],list) or len(b['events'])>100000: raise ValueError('Maximum 100000 events')
    aggregate=integer(b['overheadMicros'])
    rows=[f"A\t{epoch(b['asOf'])}",f"O\t{aggregate}"]
    for t in b['tasks']:
        if not isinstance(t,dict) or set(t)!={'id','status'} or t['status'] not in ['success','failed','pending']: raise ValueError('Invalid task fields or status')
        rows.append(f"T\t{ident(t['id'])}\t{t['status']}")
    for e in b['events']:
        if not isinstance(e,dict) or set(e)!={'id','task','attempt','micros','occurredAt','receivedAt'}: raise ValueError('Invalid event fields')
        aggregate+=integer(e['micros'])
        if aggregate>9_000_000_000_000_000: raise ValueError('Aggregate input exceeds exact display bound of 9 quadrillion microdollars')
        attempt=integer(e['attempt'],100000)
        if attempt==0: raise ValueError('Attempt starts at 1')
        rows.append('\t'.join(map(str,['E',ident(e['id']),ident(e['task']),attempt,integer(e['micros']),epoch(e['occurredAt']),epoch(e['receivedAt'])])))
    return '\n'.join(rows)+'\n'
def calculate(b):
    p=subprocess.run([str(ROOT/'.artifacts/outcome-engine')],input=normalize(b),text=True,capture_output=True,timeout=10)
    if p.returncode: raise ValueError(p.stderr.strip())
    return json.loads(p.stdout)
def fixture(mode='baseline'):
    b={'asOf':'2026-12-03T12:00:00Z','overheadMicros':45000001,'tasks':[{'id':'batch-017','status':'success'},{'id':'batch-018','status':'failed'},{'id':'batch-019','status':'success'},{'id':'batch-020','status':'pending'}],'events':[]}
    for i,(t,a,c) in enumerate([('batch-017',1,12500000),('batch-018',1,18000000),('batch-018',2,9000000),('batch-019',1,22000000),('batch-019',2,3000000),('batch-020',1,6000000)]):
        b['events'].append({'id':f'cost-{i+1}','task':t,'attempt':a,'micros':c,'occurredAt':'2026-12-03T08:00:00Z','receivedAt':'2026-12-03T08:05:00Z'})
    if mode=='duplicate':b['events'].append(dict(b['events'][0]))
    if mode=='late':b['events'][-1]['receivedAt']='2026-12-03T14:00:00Z'
    if mode=='no-success':
        for t in b['tasks']:t['status']='failed'
    return b
class Handler(BaseHTTPRequestHandler):
    def send(self,data,status=200,kind='application/json'):
        raw=json.dumps(data).encode() if kind=='application/json' else data
        self.send_response(status);self.send_header('Content-Type',kind);self.send_header('Content-Length',str(len(raw)));self.send_header('Cache-Control','no-store');self.send_header('X-Content-Type-Options','nosniff');self.send_header('Content-Security-Policy',"default-src 'self'; style-src 'self'; script-src 'self'; connect-src 'self'; object-src 'none'");self.end_headers();self.wfile.write(raw)
    def do_GET(self):
        from urllib.parse import urlparse,parse_qs
        u=urlparse(self.path)
        if u.path=='/api/example':return self.send(fixture(parse_qs(u.query).get('mode',['baseline'])[0]))
        files={'/':('index.html','text/html'),'/app.js':('app.js','text/javascript'),'/style.css':('style.css','text/css')}
        if u.path not in files:return self.send({'error':'Not found'},404)
        name,kind=files[u.path];self.send((ROOT/'public'/name).read_bytes(),kind=kind)
    def do_POST(self):
        if self.path!='/api/calculate':return self.send({'error':'Not found'},404)
        try:
            n=int(self.headers.get('Content-Length','0'))
            if not 0<n<=10_000_000:raise ValueError('Input must be at most 10 MB')
            self.send(calculate(json.loads(self.rfile.read(n))))
        except (ValueError,KeyError,TypeError,subprocess.SubprocessError) as e:self.send({'error':str(e)},400)
if __name__=='__main__':
    if not (ROOT/'.artifacts/outcome-engine').exists():raise SystemExit('Run ./build.sh first')
    port=int(os.environ.get('PORT','4333'));print(f'OutcomeLedger http://localhost:{port}',flush=True);ThreadingHTTPServer(('127.0.0.1',port),Handler).serve_forever()
