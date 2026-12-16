import test from 'node:test';
import assert from 'node:assert/strict';
import {parseAction,readModel} from '../web/runtime.js';
test('accepts explicit action names',()=>assert.equal(parseAction('save_record'),'save_record'));
test('rejects expressions and invalid actions',()=>{for(const value of ['save()', 'x;alert(1)', '', null, '../x'])assert.throws(()=>parseAction(value));});
test('reads text and checkbox models',()=>{assert.equal(readModel({type:'text',value:'hello'}),'hello');assert.equal(readModel({type:'checkbox',checked:true}),true);});
