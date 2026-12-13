// Executes selected original Vue handlers with a minimal ref/computed adapter.
// No translation of the original transition functions is used for expectations.
import {loadComponent,declaration,root,walk} from './feature-inventory.mjs';
import {stripTypeScriptTypes} from 'node:module';
import vm from 'node:vm';
import fs from 'node:fs';
import path from 'node:path';
import {createHash} from 'node:crypto';

function createHarness(name,initial={}) {
  const c=loadComponent(name);
  const events=[],watchers=[];
  const ref=value=>({value});
  const computed=fn=>Object.defineProperty({},'value',typeof fn==='function'?{get:fn}:{get:fn.get,set:fn.set});
  class KeyboardEvent {
    constructor(key=' ',repeat=false){this.key=key;this.repeat=repeat;}
    preventDefault(){}
  }
  const context={ref,computed,KeyboardEvent,MouseEvent:class {},props:{IsChecked:undefined,IsOn:undefined,FlowDirection:''},
    instance:{vnode:{props:{onToggled:args=>events.push({name:"Toggled",value:args.IsOn})}}},attrs:{},api:{},publicApi:{},emit:(name,...args)=>{
      events.push({name,value:name.startsWith('update:')?args[0]:name==='Toggled'?args[0].IsOn:undefined});
    },updateXamlBinding:(_property,value)=>events.push({name:'binding',value}),
    resolveXamlHandler:()=>undefined,resolveXamlValue:value=>value,
    sound:{play(){}},ElementSoundKind:{Invoke:0},checkboxElement:ref(null),wrapRef:ref(null),
    iconInput:{KeyDown(){},KeyUp(){},LostFocus(){}},
    resolvedContent:ref(''),resolvedIsChecked:ref(initial.value),sourceChecked:ref(initial.value===undefined?false:initial.value),
    isThreeState:ref(initial.three??false),IsThreeState:ref(initial.three??false),
    isDisabled:ref(false),IsEnabled:ref(true),IsEnabledResolved:ref(true),
    resolvedIsOn:ref(initial.value),resolvedModelValue:ref(initial.model),internalIsOn:ref(initial.value??initial.model??false),isDragging:ref(false),isPressed:ref(false),currentTx:ref(initial.value?20:0),
    getComputedStyle:()=>({direction:'ltr'}),
    watch:(source,callback,options)=>{watchers.push({source,callback});if(options?.immediate)callback(source.value,undefined);},
  };
  context.isOnValue=computed(()=>context.internalIsOn.value);
  const names=name==='CheckBox'?
    ['localChecked','boundChecked','currentValue','isChecked','isIndeterminate','emitState','publicApi','toggle','spacePressed','onKeyDown','onKeyUp','onLostFocus']:
    name==='ToggleButton'?['localChecked','IsChecked','raise','setChecked','onClick']:
    ['startX','initialChecked','moved','didToggle','activePointerId','pointerTarget','handledKey','minKnobTranslation','maxKnobTranslation','movementThreshold',
      'onWrapPointerDown','onWrapClick','setIsOn','onDown','onMove','onUp','clearPointerState','onCancel','onLostPointerCapture','keyName','handledKeys','onKeyDown','onKeyUp','onBlur'];
  // Multi-declarator statements are returned one binding at a time by declaration().
  let code=names.map(n=>declaration(c,n)).join('\n');
  const watched=name==='CheckBox'?['resolvedIsChecked','isDisabled']:name==='ToggleButton'?['sourceChecked']:['IsEnabledResolved'];
  for(const {ast,block} of c.scripts)walk(ast,node=>{
    if(node.type==='CallExpression' && node.callee.name==='watch' && (watched.includes(node.arguments[0]?.name) || name==='ToggleSwitch' && node.arguments[0]?.type==='ArrayExpression' && node.arguments[0].elements.map(x=>x.name).join(',')==='resolvedIsOn,resolvedModelValue'))code+='\n'+block.content.slice(node.start,node.end)+';';
  });
  const stateExpr=name==='CheckBox'?'currentValue.value':name==='ToggleButton'?'IsChecked.value':'Boolean(isOnValue.value)';
  code+=`\nglobalThis.read=()=>(${stateExpr});`;
  vm.createContext(context);
  vm.runInContext(stripTypeScriptTypes(code),context,{timeout:1000});
  function run(expression){vm.runInContext(expression,context,{timeout:1000});}
  const source=name==='CheckBox'?context.resolvedIsChecked:context.sourceChecked;
  let switchSource=initial.source,modelSource=initial.model;
  function notify(source,value){const previous=source.value;if(previous===value)return;source.value=value;for(const w of watchers)if(w.source===source)w.callback(value,previous);}
  return {source:c.file,hash:createHash('sha256').update(c.source).digest('hex'),step(action){
    events.length=0;
    switch(action.kind){
      case 'activate':run(name==='CheckBox'?`toggle(new KeyboardEvent(' ',${!!action.repeat}))`:name==='ToggleButton'?'onClick(undefined, {})':'onWrapClick()');break;
      case 'set':context.next=action.value;run(name==='CheckBox'?'publicApi.IsChecked=next':name==='ToggleButton'?'setChecked(next)':'setIsOn(next,true)');break;
      case 'source':
        if(name==='ToggleSwitch'){
          // Source watcher only mirrors incoming values and emits no events.
          if(switchSource!==action.value||modelSource!==action.model){switchSource=action.value;modelSource=action.model;context.resolvedIsOn.value=action.value;context.resolvedModelValue.value=action.model;for(const w of watchers)if(Array.isArray(w.source))w.callback([action.value,action.model]);}
        }else notify(source,action.unbound?undefined:action.value);break;
      case 'enabled':context.IsEnabled.value=action.value;notify(context.isDisabled,!action.value);notify(context.IsEnabledResolved,action.value);break;
      case 'three':context.isThreeState.value=action.value;context.IsThreeState.value=action.value;break;
      case 'keydown':context.event=new KeyboardEvent(action.key??' ',!!action.repeat);run('onKeyDown(event)');break;
      case 'keyup':context.event=new KeyboardEvent(action.key??' ');run('onKeyUp(event)');break;
      case 'blur':run(name==='CheckBox'?'onLostFocus({})':'onBlur()');break;
      case 'rtl':context.props.FlowDirection=action.value?'RightToLeft':'LeftToRight';break;
      case 'wrapdown':run('onWrapPointerDown()');break;
      case 'down':case 'move':case 'up':case 'cancel':case 'capturelost':
        context.pointer={pointerId:action.pointer??1,clientX:action.x??0,isPrimary:action.primary!==false,pointerType:'mouse',button:action.button??0,currentTarget:{setPointerCapture(){},hasPointerCapture(){return false}}};
        run(({down:'onDown',move:'onMove',up:'onUp',cancel:'onCancel',capturelost:'onLostPointerCapture'})[action.kind]+'(pointer)');break;
      default:throw new Error(`Unhandled ${action.kind}`);
    }
    return {action,state:context.read(),events:events.map(e=>({...e}))};
  }};
}
const A=kind=>({kind});
const cases=[
  ['CheckBox','two-state click and event order',{},[A('activate'),A('activate')]],
  ['CheckBox','three-state cycle',{three:true},[A('activate'),A('activate'),A('activate')]],
  ['CheckBox','programmatic null works in two-state mode',{},[{kind:'set',value:null},A('activate')]],
  ['CheckBox','disabled input and writable property',{},[{kind:'enabled',value:false},A('activate'),{kind:'set',value:true},{kind:'enabled',value:true},A('activate')]],
  ['CheckBox','space invokes once on release',{},[A('keydown'),{kind:'keydown',repeat:true},A('keyup'),A('keyup')]],
  ['CheckBox','blur cancels pending space',{},[A('keydown'),A('blur'),A('keyup')]],
  ['CheckBox','disable cancels pending space',{},[A('keydown'),{kind:'enabled',value:false},{kind:'enabled',value:true},A('keyup')]],
  ['CheckBox','Enter does not toggle',{},[{kind:'keydown',key:'Enter'},{kind:'keyup',key:'Enter'}]],
  ['CheckBox','keyboard repeat is ignored',{},[{kind:'activate',repeat:true}]],
  ['CheckBox','source updates are silent and unbind restores local',{},[{kind:'source',value:true},{kind:'source',unbound:true},A('activate'),{kind:'source',value:false},{kind:'source',unbound:true}]],
  ['CheckBox','unchanged source preserves local override',{value:false},[A('activate'),{kind:'source',value:false},{kind:'source',value:true}]],
  ['ToggleButton','three-state click sequence',{three:true},[A('activate'),A('activate'),A('activate')]],
  ['ToggleButton','null activates to false in two-state mode',{value:null},[A('activate')]],
  ['ToggleButton','source acknowledgement emits no duplicate',{value:false},[A('activate'),{kind:'source',value:true},{kind:'source',value:false}]],
  ['ToggleButton','disabled programmatic setter',{},[{kind:'enabled',value:false},A('activate'),{kind:'set',value:null},{kind:'set',value:null}]],
  ['ToggleSwitch','click event order',{},[A('wrapdown'),A('activate'),A('wrapdown'),A('activate')]],
  ['ToggleSwitch','programmatic setter remains enabled',{},[{kind:'enabled',value:false},{kind:'set',value:true},A('activate')]],
  ['ToggleSwitch','source updates are silent',{},[{kind:'source',value:true},{kind:'source',model:false},{kind:'source'}]],
  ['ToggleSwitch','space repeat and blur',{},[A('keydown'),{kind:'keydown',repeat:true},A('keyup'),A('keydown'),A('blur'),A('keyup')]],
  ['ToggleSwitch','arrow Home End directions',{},['ArrowRight','ArrowDown','End','Home','ArrowUp','ArrowLeft'].flatMap(key=>[{kind:'keydown',key},{kind:'keyup',key}])],
  ['ToggleSwitch','RTL horizontal directions',{},[{kind:'rtl',value:true},...['ArrowLeft','ArrowRight','ArrowUp','Home'].flatMap(key=>[{kind:'keydown',key},{kind:'keyup',key}])]],
  ['ToggleSwitch','drag below and above midpoint',{},[{kind:'down',x:100},{kind:'move',x:109},A('up'),A('activate'),{kind:'down',x:100},{kind:'move',x:110},A('up'),A('activate')]],
  ['ToggleSwitch','three pixel drag threshold',{},[{kind:'down',x:100},{kind:'move',x:103},A('up')]],
  ['ToggleSwitch','pointer cancellation and duplicate click',{},[{kind:'down',x:10},{kind:'move',x:30},A('cancel'),A('activate'),A('wrapdown'),A('activate')]],
  ['ToggleSwitch','foreign pointer cannot finish drag',{},[{kind:'down',pointer:1,x:0},{kind:'move',pointer:2,x:20},{kind:'up',pointer:2},{kind:'move',pointer:1,x:20},{kind:'up',pointer:1}]],
  ['ToggleSwitch','drag release from on state',{value:true},[{kind:'down',x:100},{kind:'move',x:90},A('up'),A('activate')]],
  ['ToggleSwitch','lost capture and disable cancel',{},[A('down'),A('capturelost'),A('activate'),A('down'),{kind:'enabled',value:false},{kind:'enabled',value:true},A('up'),A('activate')]],
];
const traces=cases.map(([component,name,initial,actions])=>{
  const harness=createHarness(component,initial);
  return {component,name,source:harness.source,sha256:harness.hash,initial,steps:actions.map(action=>harness.step(action))};
});
const output=JSON.stringify({schema:1,note:'Original Vue handlers executed in a Node VM. DOM, sound, binding transport and pointer capture are mocked.',traces},null,2)+'\n';
const file=path.join(root,'native/specs/selection-traces.json');
if(process.argv.includes('--check')){if(fs.readFileSync(file,'utf8').replaceAll('\r\n','\n')!==output)throw new Error('selection traces are stale');}
else fs.writeFileSync(file,output);
console.log(`${traces.length} source traces, ${traces.reduce((n,t)=>n+t.steps.length,0)} operations`);
