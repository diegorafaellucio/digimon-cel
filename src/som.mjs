import {readFileSync as read, writeFileSync as write} from 'node:fs'
import assert from 'node:assert/strict'
const clips={}
for(const key of ['cidade','mata','batalha']){
 const pair=['','-cel'].map(s=>read('previas/som/'+key+s+'.wav'))
 assert.equal(pair[0].length,pair[1].length)
 assert.ok(!pair[0].equals(pair[1]))
 for(const p of pair){
    assert.equal(p.readUInt32LE(24),44100)
    assert.equal(p.readUInt32LE(40),p.length-44)
 }
 clips[key]=pair.map(p=>p.subarray(44).toString('base64'))
}
write('Som.html',read('src/som.html','utf8').replace('__CLIPS__',JSON.stringify(clips)))

