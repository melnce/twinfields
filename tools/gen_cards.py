"""Turns the shared card data into the compact file the engine embeds.
usage: python3 -I gen_cards.py cards.json decks.json outdir"""
import json,re,sys,ast
src,decksrc,out=sys.argv[1:4]
D={'fury':1,'calm':2,'mind':4,'body':8,'chaos':16,'order':32}
S={'R':1,'G':2,'B':4,'O':8,'P':16,'Y':32,'A':63}
KW=['Accelerate','Action','Ambush','Assault','Backline','Deflect','Deploy','Disarm','Ganking','Hidden','Hunt','Quick-Draw','Reaction','Shield','Tank','Temporary','Unique','Vision','Weaponmaster']
cards=json.load(open(src))['cards']
def cost(s,doms):
    e=0;p=[];m=0
    for x in doms:m|=D[x]
    for t in re.findall(r'\[([^\]]+)\]',s):
        if t.isdigit(): e+=int(t)
        elif t=='C': p.append(m or 63)
        elif t in S: p.append(S[t])
        else: return None
    return {'e':e,'p':p}
def strip(t): 
    t=(t or '').replace('\r','')
    for _ in range(3): t=re.sub(r'\s*\([^()]*\)','',t)
    return t
def parse(lines,doms):
    kw={};c={};rest=[]
    for l in lines:
        l=l.strip()
        if not l: continue
        m=re.fullmatch(r'\[?(Equip|Repeat|Flow|Empower)\]?:?\s*((?:\[[0-9A-Z]+\])+)\.?',l)
        if m:
            c[m[1].lower()]=cost(m[2],doms); continue
        parts=[x.strip().rstrip('.') for x in re.split(r',\s*',l)]
        ok=[]
        for x in parts:
            m=re.fullmatch(r'\[?([A-Z][A-Za-z\-]+)(?: (\d+))?\]?',x)
            if m and m[1] in KW: ok.append((m[1],int(m[2] or 1)))
            else: ok=None;break
        if ok is not None:
            for k,v in ok: kw[k]=kw.get(k,0)+v
        else: rest.append(l)
    return kw,c,rest
res=[];seen={}
for c in cards:
    if c['type']=='token': continue
    name=c['name'].replace('\u2019',"'").rstrip('!') if c['type']!='rune' else c['name']
    full=c['name'].replace('\u2019',"'")
    p=[]
    pc=c['powerCost'] or {}
    if 'anyOf' in pc: p=[sum(D[x] for x in pc['anyOf']) or 63]*pc['amount']
    else:
        for k,v in pc.items(): p+=[D.get(k,63)]*v
    if not p and c['power']: 
        m=sum(D[x] for x in c['domains']) or 63; p=[m]*c['power']
    kw,cs,rest=parse(strip(c['text']).split('\n'),c['domains'])
    ekw,ecs,erest=parse(strip(c['effectText']).split('\n'),c['domains'])
    r={'id':c['id'],'name':full,'ty':c['type'],'sup':c['supertype'] or '','dom':sum(D[x] for x in c['domains']),
       'e':c['energy'] or 0,'p':p,'m':c['might'] or 0,'b':c['mightBonus'] or 0,'tags':c['tags'],'kw':kw,'rest':rest,
       'text':strip(c['text']),'banned':bool(c['banned'])}
    r.update(cs)
    if ekw:r['ekw']=ekw
    if erest:r['erest']=erest
    if c['effectText']: r['etext']=strip(c['effectText'])
    res.append(r)
# card text errors in the source, fixed by hand with the card image as reference
json.dump(res,open(out+'/cards.json','w'),ensure_ascii=False,separators=(',',':'))
dk=json.load(open(decksrc))
names={r['name'].rstrip('!'):r['name'] for r in res}
alias={}
def nm(n):
    n=n.replace('\u2019',"'"); n=alias.get(n,n)
    return names.get(n.rstrip('!'))or sys.stderr.write('unknown card '+n+'\n') or n
o=[]
for d in dk['decks']:
    o.append({'id':d['id'],'name':d['legend'].split(',')[0],'legend':nm(d['legend']),'champion':nm(d['chosen_champion']),
      'battlefields':[nm(x) for x in d['battlefields']],'runes':[[x['name'],x['count']] for x in d['runes']],
      'main':[[nm(x['name']),x['count']] for x in d['main_deck']],'side':[[nm(x['name']),x['count']] for x in d['sideboard']],
      'event':d.get('event',''),'placement':d.get('placement','')})
json.dump(o,open(out+'/decks.json','w'),ensure_ascii=False,separators=(',',':'))
auto=[r for r in res if not r['rest'] and not r.get('erest')]
print(len(res),'cards',len(auto),'keyword-only; decks',len(o))
