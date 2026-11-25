"use strict";
/* Jembatan aman: renderer hanya melihat API ini, tanpa akses Node. */
const { contextBridge, ipcRenderer } = require("electron");

function call(channel) {
  return function () {
    return ipcRenderer.invoke.apply(ipcRenderer, [channel].concat(
      Array.prototype.slice.call(arguments)
    ));
  };
}

contextBridge.exposeInMainWorld("api", {
  entries: {
    list: call("entries:list"),
    get: call("entries:get"),
    search: call("entries:search"),
    upsert: call("entries:upsert"),
    remove: call("entries:delete"),
    restore: call("entries:restore"),
    purge: call("entries:purge"),
    emptyTrash: call("entries:emptyTrash"),
    trash: call("entries:trash"),
    byDay: call("entries:byDay"),
    sealedDays: call("entries:sealedDays")
  },
  stats: { get: call("stats:get") },
  codices: { list: call("codices:list"), add: call("codices:add") },
  tags: { list: call("tags:list") },
  settings: { getAll: call("settings:getAll"), set: call("settings:set") },
  app: { info: call("app:info") }
});
