// Run with node 04_Analysis/Checks/check_flow.cjs. This is an in-memory DOM stub, not a browser rendering test.
'use strict';
const fs = require('fs'), path = require('path'), assert = require('node:assert/strict');
const kit=path.resolve(__dirname,'../..');
const source=fs.readFileSync(path.join(kit,'01_Assessment/SDCI.html'),'utf8').split('<script>')[1].split('</script>')[0];
const csv=fs.readFileSync(path.join(kit,'04_Analysis/Example.csv'),'utf8').trim().replaceAll('\r','');
let elements=[], answer=true, downloaded;
class Element {
  constructor(name,tag='div') {
    this.name=name;this.tag=tag;this.dataset={};this.textContent='';this.disabled=false;this.checked=false;this.isConnected=true;this.files=[];
  }
  set innerHTML(x){
    this.html=x;
    for(const e of elements.filter(e=>e.parent===this))e.isConnected=false;
    elements=elements.filter(e=>e.parent!==this);
    for(const match of x.matchAll(/<(button|input|div|details)\b([^>]*)>/g)){
      const attrs=match[2],val=k=>(attrs.match(new RegExp('\\b'+k+'="([^"]*)"'))||[])[1];
      const e=new Element(val('name'),match[1]);e.parent=this;e.id=val('id');e.type=val('type');e.value=val('value');e.checked=attrs.includes(' checked');e.disabled=attrs.includes(' disabled');
      for(const key of ['edit','reset'])if(val('data-'+key)!=null)e.dataset[key]=val('data-'+key);
      elements.push(e);
    }
  }
  querySelectorAll(q){
    const own=elements.filter(e=>e.parent===this);
    if(q==='input[type=radio]')return own.filter(e=>e.type==='radio');
    if(q.startsWith('input[name='))return own.filter(e=>e.name===q.slice(11,-1));
    if(q.startsWith('[data-'))return own.filter(e=>e.dataset[q.slice(6,-1)]!=null);
    throw Error(q)
  }
  focus(){}
  remove(){}
  click(){
    if(this.disabled)throw Error('Cannot click disabled control '+this.id);
    if(this.tag==='a'){downloaded={name:this.download,blob:this.href};return}
    if(this.tag==='input'){
      if(this.type==='checkbox')this.checked=!this.checked;
      if(this.type==='radio'){elements.filter(e=>e.name===this.name).forEach(e=>e.checked=false);this.checked=true}
      return this.onchange({target:this});
    }
    return this.onclick();
  }
}
const app=new Element('app'), nav=new Element('nav');
const document={querySelector:q=>q==='#app'?app:q==='#nav'?nav:elements.find(el=>el.id===q.slice(1)),body:{append(){}},createElement:tag=>new Element('',tag)};
let prints=0;
const window={scrollTo(){},print(){prints++}};
const URL={createObjectURL:blob=>blob,revokeObjectURL(){}};
const confirm=()=>answer;
const hooks=new Function('document','window','URL','confirm','setTimeout',source+';return {getData:()=>data,stage:()=>stage,D,DEMO,fmt,personal};')(document,window,URL,confirm,()=>{});
const $=id=>{let el=document.querySelector('#'+id);assert(el,'Missing '+id);return el};
const click=id=>$(id).click();
const pick=(k,v)=>elements.find(e=>e.name==='q'+k && +e.value===v).click();
const homeCheck=()=>{assert.equal(hooks.stage(),'home');assert(hooks.getData().flat(2).every(v=>v===null))};
function enter(m){
  assert($('start').disabled);
  click('agree');click('start');
  assert(!elements.some(e=>e.checked));
  m.forEach((ratings,i)=>{
    assert.equal(hooks.stage(),'question');
    if(!i){
      pick(0,0);app.querySelectorAll('[data-reset]')[0].click();assert(!elements.some(e=>e.checked));
    }
    if(ratings.every(v=>v===null)){
      pick(0,1);answer=false;click('skip');assert(elements.some(e=>e.checked));
      answer=true;click('skip');return;
    }
    ratings.forEach((v,k)=>{if(v!==null)pick(k,v)});
    click('next');
    if(!i){click('prev');assert.equal(elements.filter(e=>e.checked).length,ratings.filter(v=>v!==null).length);click('next')}
  });
  assert(app.html.includes('class="num">'+hooks.fmt(hooks.personal(m).value)+'</p>'));
  app.querySelectorAll('[data-edit]')[11].click();click('next');
}
function reveal(){
  assert($('show').disabled);click('a');assert($('show').disabled);click('b');assert(!$('show').disabled);click('a');assert($('show').disabled);click('a');click('show');
}
async function shown(matrix){
  assert.equal(hooks.stage(),'report');assert.deepEqual(hooks.getData(),matrix);
  assert.equal((app.html.match(/class="domain"/g)||[]).length,12);
  downloaded=null;
  const before=prints;
  if(!app.html.includes('Fictional example')){
    answer=false;click('csv');assert.equal(downloaded,null);
    click('print');assert.equal(prints,before);answer=true;
  }
  click('print');assert.equal(prints,before+1);
  click('csv');const out=(await downloaded.blob.text()).trim().replaceAll('\r','');
  if(matrix===hooks.DEMO)assert.equal(out,csv);
  else assert.deepEqual(out.split('\n').slice(1).map(x=>x.split(',').slice(2).map(x=>x===''?null:+x)),matrix.flat());
  click('done');homeCheck();
}
const file=(name,txt)=>({name, size:txt.length,lastModified:5,text:async()=>txt});
async function run(){
  homeCheck();
  const design=path.join(kit,'fixtures');
  const pair=['A','B'].map(p=>JSON.parse(fs.readFileSync(path.join(design,'Fictional_'+p+'_v0.1.json'),'utf8')).ratings);
  assert.deepEqual(pair,hooks.DEMO);
  const bank=JSON.parse(fs.readFileSync(path.join(kit,'02_Forms/Item_Bank.json'),'utf8'));
  assert.deepEqual(bank, hooks.D);
  for(const pdf of ['Personal_Questionnaire.pdf','Paper_Scoring_and_Conversation.pdf']){
    assert(app.html.includes('../02_Forms/'+pdf));
    assert(fs.existsSync(path.join(kit,'02_Forms',pdf)));
  }
  console.log('Paper links, question bank and example files PASS');
  click('example');await shown(hooks.DEMO);console.log('Example, CSV and reset PASS');
  click('together');enter(hooks.DEMO[0]);click('finish');assert(!elements.some(e=>e.tag==='input'));click('beginB');enter(hooks.DEMO[1]);click('finish');reveal();await shown(hooks.DEMO);console.log('Handoff, editing, dual consent, CSV export and refusal PASS');
  const matrix=structuredClone(hooks.DEMO);for(let i=0;i<4;i++)matrix[0][i].fill(null);matrix[1][4][0]=0;matrix[1][10][1]=null;matrix[1][7][4]=null;
  const files=[];
  for(let p of [0,1]){
    click('solo');enter(matrix[p]);click('finish');const txt=await downloaded.blob.text();assert.deepEqual(JSON.parse(txt).ratings,matrix[p]);files.push(file('p'+p+'.json',txt));click('clear');homeCheck();
  }
  console.log('Single answers, zeros, skips, withheld private average and JSON downloads PASS');
  click('join');$('fileA').files=[files[0]];await click('load');assert($('err').textContent);$('fileB').files=[files[0]];await click('load');assert($('err').textContent.includes('same file'));
  const bad=['wrong', '{}','null','[]','x'.repeat(26000),JSON.stringify({format:'bad',ratings:matrix[1]}),JSON.stringify({format:'SDCI-0.1',ratings:matrix[1].slice(1)})];
  for(const v of [0.5,-1,11,false,{},[],'2']){
    const ratings=structuredClone(matrix[1]);ratings[0][0]=v;bad.push(JSON.stringify({format:'SDCI-0.1',ratings}));
  }
  for(const txt of bad){$('fileB').files=[file('bad.json',txt)];$('err').textContent='';await click('load');assert($('err').textContent)}
  console.log('Rejected 14 malformed/invalid inputs, duplicate file selection and missing file PASS');
  $('fileB').files=[files[1]];await click('load');click('exit');homeCheck();
  click('join');$('fileA').files=[files[0]];$('fileB').files=[files[1]];await click('load');reveal();
  assert(app.html.includes('averages are withheld'));await shown(matrix);
  console.log('Two-file recombination, consent decline, withheld shared scores and export with blanks PASS');
}
run().catch(e=>{console.error(e);process.exitCode=1});
