#!/usr/bin/env julia

using Pkg
Pkg.activate(@__DIR__)

using JSON, Downloads

schema = JSON.parsefile(Downloads.download("https://endpoints.bsky.app/openapi.bluesky-app.json"))

targets = Dict([
    "/xrpc/app.bsky.feed.getPosts" => ["200"],
    "/xrpc/app.bsky.feed.getFeed" => ["200"],
    "/xrpc/app.bsky.feed.getPostThread" => ["200"],
    "/xrpc/app.bsky.actor.getProfile" => ["200"],
    "/xrpc/com.atproto.repo.deleteRecord" => ["200"],
    "/xrpc/com.atproto.repo.createRecord" => ["200"]
])

endpoints = schema["paths"]
types = schema["components"]["schemas"]

overrides = Dict([
    "com.atproto.label.defs.label.property.uri" => "String"
])

struct TypeDefs
    in_progress :: Set{String}
    defined :: Set{String}
    definitions :: Vector{String}
    endpointdefinitions :: Vector{String}
end

function endpoint(typedefs, endpoint, responses)
    schema = endpoints[endpoint]
    for method in ["get", "post", "query", "put", "delete", "patch"]
        if !(method in keys(schema))
            continue
        end
        opschema = schema[method]
        typename = opschema["operationId"]
        parameters = get(opschema, "parameters", nothing)
        if !isnothing(parameters)
            typefor(typedefs, "$method.$typename.parameters", Dict([
                "type" => "object",
                "required" => [p["name"] for p in parameters if get(p, "required", false)],
                "properties" => [p["name"] => p["schema"] for p in parameters]
            ]); isendpoint = true)
        end
        body = get(opschema, "requestBody", Dict())
        bodycontent = get(body, "content", Dict())
        bodytyped = get(bodycontent, "application/json", Dict())
        bodyschema = get(bodytyped, "schema", nothing)
        if !isnothing(bodyschema)
            typefor(typedefs, "$method.$typename.body", bodyschema; isendpoint = true)
        end
        for code in responses
            respschema = opschema["responses"][code]["content"]["application/json"]["schema"]
            typefor(typedefs, "$method.$typename.$code", respschema; isendpoint = true, requiredefn = true)
        end
    end
end

function makerustname(type)
    join([uppercasefirst(w) for w in split(type, '.')])
end

function typefor(typedefs, type, schema; isenumentry = false, isendpoint = false, requiredefn = false)
    println("Generating $type...")
    kind = get(schema, "type", nothing)
    out = nothing
    if type in keys(overrides)
        out = overrides[type]
    elseif "\$ref" in keys(schema)
        ref = schema["\$ref"]
        ref = replace(ref, r"^#\/components\/schemas\/" => "")
        rustname = makerustname(ref)
        if ref in typedefs.in_progress
            out = "Box<$rustname>"
        elseif ref in typedefs.defined
            out = rustname
        else
            out = typefor(typedefs, ref, types[ref])
            push!(typedefs.defined, ref)
        end
    elseif isempty(schema)
        out = "Value"
    elseif "oneOf" in keys(schema)
        rusttypename = makerustname(type)
        oneof = schema["oneOf"]
        push!(typedefs.in_progress, type)
        isallrefs = all(["\$ref" in keys(option) for option in oneof])
        isanytokens = any([begin
            "\$ref" in keys(option) && begin
                ref = replace(option["\$ref"], r"^#\/components\/schemas\/" => "")
                get(types[ref], "type", nothing) == "string" && get(types[ref], "format", nothing) == "token"
            end
        end for option in oneof])
        lines = String[]
        try
            optionnames = nothing
            takelast = 0
            while isnothing(optionnames) || length(optionnames) != length(unique(optionnames))
                optionnames = [begin
                    optionmaybetype = get(option, "type", nothing)
                    optionname = if "\$ref" in keys(option)
                        join([uppercasefirst(s) for s in split(option["\$ref"], ".")][end-takelast:end])
                    elseif optionmaybetype == "string"
                        uppercasefirst(replaceall(get(option, "format", "string"), r"^[a-zA-Z0-9]" => ""))
                    elseif !isnothing(optionmaybetype)
                        uppercasefirst(optionmaybetype)
                    else
                        "Option$i"
                    end
                end for (i, option) in enumerate(oneof)]
                takelast += 1
            end
            for (i, option) in enumerate(oneof)
                optionname = optionnames[i]
                istoken = false
                isref = false
                if "\$ref" in keys(option)
                    isref = true
                    ref = replace(option["\$ref"], r"^#\/components\/schemas\/" => "")
                    if isallrefs
                        push!(lines, "#[serde(rename = \"$ref\")]")
                    end
                    istoken = get(types[ref], "type", nothing) == "string" && get(types[ref], "format", nothing) == "token"
                end
                if !isref
                    push!(lines, "#[serde(untagged)]")
                end
                if !istoken
                    defn = typefor(typedefs, "$type.enum.$(lowercasefirst(optionname))", option; isenumentry = true, isendpoint = isendpoint)
                    push!(lines, "$optionname$defn,")
                else
                    push!(lines, "$optionname,")
                end
            end
        finally
            if type in typedefs.in_progress
                pop!(typedefs.in_progress, type)
            end
        end
        if isallrefs
            push!(lines, "#[serde(untagged)]")
        end
        push!(lines, "Unknown(Value)")
        defstr = """
        #[derive(Serialize, Deserialize, Debug, Clone)]
        #[serde(rename_all = "camelCase")]
        #[serde(tag = "\$type")]
        pub enum $(rusttypename) {
        $(join(["    $line\n" for line in lines]))}
        """
        push!(if isendpoint typedefs.endpointdefinitions else typedefs.definitions end, defstr)
        out = rusttypename
    elseif kind == "object"
        rusttypename = makerustname(type)
        required = Set{String}(get(schema, "required", []))
        properties = get(schema, "properties", Dict())
        lines = String[]
        if !isenumentry
            push!(typedefs.in_progress, type)
        end
        try
            for (name, def) in properties
                optional = !(name in required)
                if optional
                    push!(lines, "#[serde(skip_serializing_if = \"Option::is_none\")]")
                end
                push!(lines, "$(if isenumentry "" else "pub " end)$(
                    lowercase(replace(name, r"([a-z\d])([A-Z])" => s"\1_\2"))
                ): $(begin
                    t = typefor(typedefs, "$(type).property.$(name)", def; isendpoint = isendpoint)
                    if optional
                        "Option<$t>"
                    else
                        t
                    end
                end),")
            end
        finally
            if type in typedefs.in_progress
                pop!(typedefs.in_progress, type)
            end
        end
        if isenumentry
            return "{ $(join(lines, " ")) }"
        else
            defstr = """
            #[derive(Serialize, Deserialize, Debug, Clone)]
            #[serde(rename_all = "camelCase")]
            pub struct $(rusttypename) {
            $(join(["    $line\n" for line in lines]))}
            """
            push!(if isendpoint typedefs.endpointdefinitions else typedefs.definitions end, defstr)
            out = rusttypename
        end
    elseif kind == "array"
        itemtype = typefor(typedefs, "$(type).array.item", schema["items"]; isendpoint = isendpoint)
        out = "Vec<$(itemtype)>"
    elseif kind == "string"
        format = get(schema, "format", nothing)
        if isnothing(format)
            out = "String"
        elseif format == "uri"
            out = "Url"
        elseif format == "record-key"
            out = "RKey"
        elseif format == "tid"
            out = "TID"
        elseif format == "at-uri"
            out = "RecordUri"
        elseif format == "at-identifier"
            out = "AtIdentifier"
        elseif format == "cid"
            out = "CID"
        elseif format == "date-time"
            out = "Timestamp"
        elseif format == "byte"
            out = "Base64"
        elseif format == "did"
            out = "DID"
        elseif format == "nsid"
            out = "NSID"
        elseif format == "handle"
            out = "Handle"
        elseif format == "token"
            error("Accessing a raw token type does not make sense")
        else
            error("Unhandled string format $(format)")
        end
    elseif kind == "float"
        out = "f64"
    elseif kind == "boolean"
        out = "bool"
    elseif kind == "integer"
        tmin = get(schema, "minimum", typemin(Int))
        out = if tmin >= 0
            "u64"
        else
            "i64"
        end
    else
        error("Unhandled type for schema $(schema)")
    end
    if isenumentry
        return "($(out))"
    elseif requiredefn
        if kind != "object" && !("oneOf" in keys(schema))
            # Not a struct or enum
            push!(if isendpoint typedefs.endpointdefinitions else typedefs.definitions end, """
            #[derive(Serialize, Deserialize, Debug, Clone)]
            #[serde(rename_all = "camelCase")]
            pub struct $(makerustname(type))(pub $out);
            """)
        end
        return out
    else
        return out
    end
end

typeheaders = """
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::utils::Base64;
use crate::patterns::*;
"""

extraendpointheaders = """
use crate::bsky::types::*;
"""

defns = TypeDefs(Set(), Set(), [], [])
for (e, responses) in targets
    endpoint(defns, e, responses)
end

modpath = joinpath(@__DIR__, "../src/bsky")
mkpath(modpath)

write(joinpath(modpath, "types.rs"), """
$typeheaders
$(join(defns.definitions, "\n"))
""")

write(joinpath(modpath, "endpoints.rs"), """
$typeheaders
$extraendpointheaders
$(join(defns.endpointdefinitions, "\n"))
""")
