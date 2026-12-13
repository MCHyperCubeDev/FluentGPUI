import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {createHash} from 'node:crypto';
import {execFileSync} from 'node:child_process';
import {parse as parseSfc} from '@vue/compiler-sfc';
import {parse} from '@babel/parser';

export const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'../..');
export function loadComponent(name) {
  const file=`src/components/${name}.vue`;
  const source=fs.readFileSync(path.join(root,file),'utf8').replaceAll('\r\n','\n');
  const {descriptor,errors}=parseSfc(source,{filename:file});
  if(errors.length) throw new Error(`${file}: ${errors.join('\n')}`);
  const scripts=[descriptor.script,descriptor.scriptSetup].filter(Boolean).map(block=>({
    block,ast:parse(block.content,{sourceType:'module',plugins:['typescript']})
  }));
  return {file,source,descriptor,scripts};
}
export function walk(node,visit) {
  if(!node || typeof node!=='object') return;
  if(typeof node.type==='string') visit(node);
  for(const [key,value] of Object.entries(node)) {
    if(key==='loc' || key==='comments' || key==='tokens') continue;
    if(Array.isArray(value)) value.forEach(child=>walk(child,visit));
    else if(value && typeof value==='object') walk(value,visit);
  }
}
export function declaration(component,name) {
  for(const {block,ast} of component.scripts) {
    for(const node of ast.program.body) {
      if(node.type==='VariableDeclaration') {
        const d=node.declarations.find(d=>d.id.name===name);
        if(d) return `${node.kind} ${block.content.slice(d.start,d.end)};`;
      }
      if(node.type==='FunctionDeclaration' && node.id.name===name) return block.content.slice(node.start,node.end);
    }
  }
  throw new Error(`${component.file}: declaration ${name} missing`);
}
function unwrap(node) {
  while(node && ['TSAsExpression','TSSatisfiesExpression','TSNonNullExpression'].includes(node.type))node=node.expression;
  return node;
}
function inventory(name) {
  const c=loadComponent(name);
  const props=[],events=[],exposed=[],unresolved=[],functions=[],imports=[];
  for(const {block,ast} of c.scripts) {
    const raw=n=>n?block.content.slice(n.start,n.end):null;
    const line=n=>block.loc.start.line+n.loc.start.line-1;
    const definitions=new Map();
    const defaults=new Map();
    for(const statement of ast.program.body) {
      if(statement.type==='VariableDeclaration')for(const d of statement.declarations)if(d.id.name)definitions.set(d.id.name,d.init);
      if(statement.type==='ImportDeclaration')imports.push(statement.source.value);
      if(statement.type==='TSInterfaceDeclaration')definitions.set(statement.id.name,statement.body);
      if(statement.type==='TSTypeAliasDeclaration')definitions.set(statement.id.name,statement.typeAnnotation);
    }
    walk(ast,n=>{if(n.type==='CallExpression' && n.callee.name==='withDefaults')defaults.set(n.arguments[0],n.arguments[1]);});
    const resolve=n=>n?.type==='Identifier'&&definitions.has(n.name)?definitions.get(n.name):n;
    walk(ast,node=>{
      if(node.type==='FunctionDeclaration' && node.id)functions.push({name:node.id.name,line:line(node)});
      if(node.type==='VariableDeclarator' && node.id.name && ['ArrowFunctionExpression','FunctionExpression'].includes(node.init?.type))functions.push({name:node.id.name,line:line(node)});
      if(node.type!=='CallExpression' || !['defineProps','defineEmits','defineExpose'].includes(node.callee.name))return;
      const macro=node.callee.name;
      let arg=unwrap(resolve(node.arguments[0]));
      if(macro==='defineExpose' && (arg?.type==='CallExpression' && ['proxyRefs','reactive','markRaw'].includes(arg.callee.name) || arg?.type==='NewExpression' && arg.callee.name==='Proxy'))arg=unwrap(resolve(arg.arguments[0]));
      if(!arg) {
        let annotation=node.typeArguments?.params[0];
        if(annotation?.type==='TSTypeReference')annotation=definitions.get(annotation.typeName.name);
        const members=annotation?.members??annotation?.body;
        if(Array.isArray(members)) {
          const values=defaults.get(node)?.properties??[];
          for(const member of members) {
            const key=member.key?.name??member.key?.value;
            if(key===undefined){unresolved.push({macro,line:line(member),source:raw(member)});continue;}
            if(macro==='defineProps')props.push({name:key,type:raw(member.typeAnnotation?.typeAnnotation),default:raw(values.find(v=>(v.key?.name??v.key?.value)===key)?.value),line:line(member)});
            else if(macro==='defineEmits')events.push(key);
          }
        } else unresolved.push({macro,line:line(node),source:raw(node)});
        return;
      }
      if(arg.type==='ArrayExpression') {
        const destination=macro==='defineProps'?props:events;
        for(const item of arg.elements) {
          if(item?.type==='StringLiteral')destination.push(macro==='defineProps'?{name:item.value,type:null,default:null,line:line(item)}:item.value);
          else unresolved.push({macro,line:line(node),source:raw(item)});
        }
      } else if(arg.type==='ObjectExpression') {
        for(const p of arg.properties) {
          const key=p.key?.name??p.key?.value;
          if(p.type==='SpreadElement'||key===undefined){unresolved.push({macro,line:line(p),source:raw(p)});continue;}
          if(macro==='defineEmits'){events.push(key);continue;}
          if(macro==='defineExpose'){exposed.push(key);continue;}
          const value=unwrap(p.value);
          const options=value?.type==='ObjectExpression'?value.properties:[];
          props.push({name:key,type:raw(options.find(x=>(x.key?.name??x.key?.value)==='type')?.value??(options.length?null:p.value)),
            default:raw(options.find(x=>(x.key?.name??x.key?.value)==='default')?.value),line:line(p)});
        }
      } else unresolved.push({macro,line:line(node),source:raw(arg)});
    });
  }
  const handlers=[],slots=[];
  function template(node) {
    if(!node||typeof node!=='object')return;
    if(node.type===1) {
      if(node.tag==='slot')slots.push(node.props.find(p=>p.name==='name')?.value?.content??'default');
      for(const p of node.props??[])if(p.type===7 && p.name==='on')handlers.push({event:p.arg?.content??'(dynamic)',handler:p.exp?.content??'',line:p.loc.start.line});
    }
    for(const child of node.children??[])template(child);
  }
  template(c.descriptor.template?.ast);
  return {name,source:c.file,sha256:createHash('sha256').update(c.source).digest('hex'),
    props,events:[...new Set(events)],exposed:[...new Set(exposed)],handlers,slots:[...new Set(slots)],
    functions,imports:[...new Set(imports)],unresolved};
}
export function generate() {
  const controls=fs.readdirSync(path.join(root,'src/components')).filter(f=>f.endsWith('.vue')).sort().map(f=>inventory(f.slice(0,-4)));
  const baseline=JSON.parse(fs.readFileSync(path.join(root,'native/specs/baseline.json'),'utf8')).revision;
  execFileSync('git',['rev-parse','--verify',`${baseline}^{commit}`],{cwd:root,stdio:'pipe'});
  for(const control of controls) {
    const original=execFileSync('git',['show',`${baseline}:${control.source}`],{cwd:root});
    if(createHash('sha256').update(original.toString('utf8').replaceAll('\r\n','\n')).digest('hex')!==control.sha256) {
      throw new Error(`${control.source} differs from baseline ${baseline}. Review the source change and update native/specs/baseline.json to its verified commit before regenerating contracts.`);
    }
  }
  const data={schema:1,baseline,note:'Static source inventory. Inherited/imported contracts and runtime semantics require manual review. This is not a migration completion report.',controls};
  const lines=['# 原 Vue 控件特性索引','',`源码基线提交为 \`${baseline}\`，共 ${controls.length} 个 Vue 文件。`,'',
    '此索引由 AST 提取，记录源码中声明的属性、默认表达式、事件、公开成员和模板输入处理器。默认值为源码表达式，不能全部视为运行时解析结果。继承属性、导入的属性对象、运行时绑定和具体状态机需继续人工核对。此索引不代表 Rust 已复刻这些特性。','',
    '重新生成需执行 `npm ci --prefix native/tools` 与 `node native/tools/feature-inventory.mjs`。用 `--check` 检查源码与索引是否一致。',''];
  for(const c of controls) {
    lines.push(`## ${c.name}`,'',`源码 [${c.source}](../${c.source})。`,'');
    if(c.props.length){lines.push('| 属性 | 类型表达式 | 默认表达式 |','| --- | --- | --- |');for(const p of c.props)lines.push(`| ${p.name} | ${escape(p.type)} | ${escape(p.default)} |`);lines.push('');}
    lines.push(`声明事件为 ${c.events.length?c.events.map(x=>'`'+x+'`').join('、'):'无静态声明'}。`,'',
      `公开成员为 ${c.exposed.length?c.exposed.map(x=>'`'+x+'`').join('、'):'无可静态解析的公开成员'}。`,'');
    if(c.handlers.length)lines.push('模板事件处理器包括 '+[...new Set(c.handlers.map(x=>`\`${x.event}\` → \`${x.handler}\``))].join('、')+'。','');
    if(c.unresolved.length)lines.push(`有 ${c.unresolved.length} 处宏表达式需要进一步解析，详见 source-contracts.json。`,'');
  }
  const outputs=[['native/specs/source-contracts.json',JSON.stringify(data,null,2)+'\n'],['native/FEATURES.md',lines.join('\n')]];
  for(const [file,content] of outputs) {
    if(process.argv.includes('--check')) {if(!fs.existsSync(path.join(root,file))||fs.readFileSync(path.join(root,file),'utf8').replaceAll('\r\n','\n')!==content)throw new Error(`${file} is stale`);}
    else fs.writeFileSync(path.join(root,file),content);
  }
  console.log(`${controls.length} controls, ${controls.reduce((n,c)=>n+c.props.length,0)} property declarations, ${controls.reduce((n,c)=>n+c.unresolved.length,0)} unresolved macro expressions`);
}
function escape(value) {return value==null?'未显式声明':'`'+value.replaceAll('|','\\|').replaceAll('\n',' ')+'`';}
if(process.argv[1]===fileURLToPath(import.meta.url))generate();
