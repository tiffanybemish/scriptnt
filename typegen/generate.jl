#!/usr/bin/env julia

using Pkg
Pkg.activate(@__DIR__)

using JSON, Downloads

overrides = Dict([
    # TODO: better URI handling in general; I want to allow these types of URI but also exclude insecure URIs (e.g., javascript)
    "com.atproto.label.defs#label.property.uri" => "String"
])

struct TypeDefs
    in_progress :: Set{String}
    defined :: Dict{String, String}
    records :: Dict{String, String}
    definitions :: Vector{String}
    endpointdefinitions :: Vector{String}
    recorddefinitions :: Vector{String}
end

lexicacache = Dict()

namemappings = Dict([
    "type" => "at_type",
    "ref" => "reference"
])

function getlexicon(name)
    println("Fetching lexicon for $name...")
    parts = split(name, '#')
    fragment = if length(parts) > 1 parts[2] else "main" end
    name = parts[1]
    json = if name in keys(lexicacache)
        lexicacache[name]
    else
        domain = join(reverse(split(name, '.')[1:end-1]), '.')
        records = readchomp(`dig +short TXT $("_lexicon.$domain")`)
        did = match(r"\"did=([^\"]+)\"", records).captures[1]
        JSON.parsefile(
            Downloads.download("https://slingshot.microcosm.blue/xrpc/com.atproto.repo.getRecord?repo=$did&collection=com.atproto.lexicon.schema&rkey=$name")
        )
    end
    json["value"]["defs"][fragment]
end

⋄(collection, key) = get(collection, key, nothing)
⋄(::Nothing, _) = nothing

function makerustname(type)
    join([uppercasefirst(w) for w in split(type, r"[.#]")])
end

# TODO: generate nested struct types (array items, properties, enum entries) in modules

function lexicontypefor(typedefs, typefrom, type, schema; defns = typedefs.definitions, requiredefn = false)
    println("Generating $type...")
    kind = schema ⋄ "type"
    isdefined = false
    out = if type in keys(overrides)
        overrides[type]
    elseif kind == "integer"
        minint = get(schema, "minimum", typemin(Int))
        out = if minint >= 0
            "u64"
        else
            "i64"
        end
    elseif kind == "boolean"
        out = "bool"
    elseif kind == "string"
        format = schema ⋄ "format"
        if format === nothing
            "String"
        elseif format == "at-identifier"
            "AtIdentifier"
        elseif format == "at-uri"
            "RecordUri"
        elseif format == "cid"
            "CID"
        elseif format == "datetime"
            "Timestamp"
        elseif format == "did"
            "DID"
        elseif format == "handle"
            "Handle"
        elseif format == "nsid"
            "NSID"
        elseif format == "tid"
            "TID"
        elseif format == "record-key"
            "RKey"
        elseif format == "uri"
            "Url" #override as needed! For e.g. labels
        elseif format == "language"
            "String"
        end
    elseif kind == "bytes"
        "Bytes"
    elseif kind == "cid-link"
        "Link"
    elseif kind == "blob"
        "Blob"
    elseif kind == "array"
        items = schema["items"]
        delegated = lexicontypefor(typedefs, typefrom, "$type.items", items)
        "Vec<$delegated>"
    elseif kind == "object" || kind == "params"
        isdefined = true
        required = Set(get(schema, "required", []))
        nullable = Set(get(schema, "nullable", []))
        properties = schema["properties"]
        push!(typedefs.in_progress, type)
        rusttypename = makerustname(type)
        lines = String[]
        try
            for (property, propschema) in properties
                if property in keys(namemappings)
                    push!(lines, "#[serde(rename = \"$property\")]")
                    property = namemappings[property]
                end
                default = propschema ⋄ "default"
                defaulted = !isnothing(default) && (
                    default == 0 ||
                    default == "" ||
                    default == false
                )
                if defaulted
                    push!(lines, "#[serde(default)]")
                end
                optional =  (!defaulted && !(property in required)) || property in nullable
                if optional && !(property in nullable)
                    push!(lines, "#[serde(skip_serializing_if = \"Option::is_none\")]")
                end
                push!(lines, "pub $(
                    lowercase(replace(property, r"([a-z\d])([A-Z])" => s"\1_\2"))
                ): $(begin
                    t = lexicontypefor(typedefs, typefrom, "$(type).property.$(property)", propschema)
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

        defstr = """
        #[derive(Serialize, Deserialize, Debug, Clone)]
        #[serde(rename_all = "camelCase")]
        pub struct $(rusttypename) {
        $(join(["    $line\n" for line in lines]))}
        """
        push!(defns, defstr)
        rusttypename
    elseif kind == "permission"
        error("'permission-set' primary type (and nested 'permission') is not currently supported")
    elseif kind == "token"
        error("'token' type does not have a direct string representation")
    elseif kind == "ref"
        ref = schema["ref"]
        ref = if startswith(ref, '#')
            "$(split(typefrom, '#')[1])$ref"
        else
            ref
        end
        ref = replace(ref, r"#main$" => "")
        if ref in typedefs.in_progress
            # Anything in-progress is surely a struct or enum
            rustname = makerustname(ref)
            "Box<$rustname>"
        elseif ref in keys(typedefs.defined)
            typedefs.defined[ref]
        else
            referenced = getlexicon(ref)
            out = lexicontypefor(typedefs, ref, ref, referenced)
            typedefs.defined[ref] = out
            out
        end
    elseif kind == "union"
        isdefined = true
        rusttypename = makerustname(type)
        push!(typedefs.in_progress, type)
        lines = String[]
        try
            refs = schema["refs"]
            optionnames = nothing
            takelast = 0
            while isnothing(optionnames) || length(optionnames) != length(unique(optionnames))
                optionnames = [
                    join([uppercasefirst(s) for s in split(option, r"[.#]")][end-takelast:end])
                for option in refs]
                takelast += 1
            end

            for (i, ref) in enumerate(refs)
                ref = if startswith(ref, '#')
                    "$(split(typefrom, '#')[1])$ref"
                else
                    ref
                end
                ref = replace(ref, r"#main$" => "")
                push!(lines, "#[serde(rename = \"$ref\")]")
                defn = if ref in typedefs.in_progress
                    # Anything in-progress is surely a struct or enum
                    rustname = makerustname(ref)
                    "Box<$rustname>"
                elseif ref in keys(typedefs.defined)
                    typedefs.defined[ref]
                else
                    referenced = getlexicon(ref)
                    out = lexicontypefor(typedefs, ref, ref, referenced)
                    typedefs.defined[ref] = out
                    out
                end
                push!(lines, "$(optionnames[i])($defn),")
            end
        finally
            if type in typedefs.in_progress
                pop!(typedefs.in_progress, type)
            end
        end

        push!(lines, "#[serde(untagged)]")
        push!(lines, "Unknown(Value)")
        defstr = """
        #[derive(Serialize, Deserialize, Debug, Clone)]
        #[serde(rename_all = "camelCase")]
        #[serde(tag = "\$type")]
        pub enum $(rusttypename) {
        $(join(["    $line\n" for line in lines]))}
        """
        push!(defns, defstr)
        rusttypename
    elseif kind == "unknown"
        "Value"
    elseif kind == "record"
        recordschema = schema["record"]
        out = lexicontypefor(typedefs, typefrom, type, recordschema; defns = typedefs.recorddefinitions, requiredefn = true)
        typedefs.records[type] = makerustname(type)
        out
    elseif kind == "query"
        parameters = schema ⋄ "parameters"
        if !isnothing(parameters)
            lexicontypefor(typedefs, typefrom, "$type.parameters", parameters; defns = typedefs.endpointdefinitions, requiredefn = true)
        end
        outschema = schema ⋄ "output" ⋄ "schema"
        if !isnothing(outschema)
            lexicontypefor(typedefs, typefrom, "$type.output", outschema; defns = typedefs.endpointdefinitions, requiredefn = true)
        end
        return nothing
    elseif kind == "procedure"
        parameters = schema ⋄ "parameters"
        if !isnothing(parameters)
            lexicontypefor(typedefs, typefrom, "$type.parameters", parameters; defns = typedefs.endpointdefinitions, requiredefn = true)
        end
        outschema = schema ⋄ "output" ⋄ "schema"
        if !isnothing(outschema)
            lexicontypefor(typedefs, typefrom, "$type.output", outschema; defns = typedefs.endpointdefinitions, requiredefn = true)
        end
        inschema = schema ⋄ "input" ⋄ "schema"
        if !isnothing(inschema)
            lexicontypefor(typedefs, typefrom, "$type.input", inschema; defns = typedefs.endpointdefinitions, requiredefn = true)
        end
        return nothing
    elseif kind == "subscription" ||
           kind == "permission-set" ||
           kind == "space"
        error("Only 'record', 'query', and 'procedure' primary types are currently supported")
    else
        error("Unknown type '$kind'")
    end

    enum = get(schema, "enum", schema ⋄ "knownValues")
    if !isnothing(enum)
        rusttypename = makerustname(type)
        isdefined = true
        defstr = if kind == "string"
            optionnames = nothing
            takelast = 0
            while isnothing(optionnames) || length(optionnames) != length(unique(optionnames))
                optionnames = [
                    join([uppercasefirst(s) for s in split(option, r"[.#]")][end-takelast:end])
                for option in enum]
                takelast += 1
            end
            """
            #[derive(Serialize, Deserialize, Debug, Clone)]
            pub enum $(rusttypename) {
            $(join(["    #[serde(rename = \"$val\")]\n    $name," for (name, val) in zip(optionnames, enum)], "\n"))
                #[serde(untagged)]
                $(if "Unknown" in optionnames "Other" else "Unknown" end)($out)
            }
            """
        elseif kind == "integer"
            """
            #[derive(Serialize, Deserialize, Debug, Clone)]
            #[serde(into = "$out", from = "$out")]
            pub enum $(rusttypename) {
            $(join(["    Option$val," for val in enum], "\n"))
                Unknown($out)
            }

            impl From<$rusttypename> for $out {
                fn from(s: $rusttypename) -> Self {
                    match s {
            $(join(["            $rusttypename::Option$val => $val," for val in enum], "\n"))
                        $rusttypename::Unknown(n) => n,
                    }
                }
            }

            impl From<$out> for $rusttypename {
                fn from(n: $out) -> Self {
                    match n {
            $(join(["            $val => $rusttypename::Option," for val in enum], "\n"))
                        other => $rusttypename::Unknown(other),
                    }
                }
            }
            """
        else
            error("Cannot handle enum for type 'kind'")
        end
        push!(defns, defstr)
        out = rusttypename
    end

    if requiredefn && !isdefined
        if kind != "object" && kind != "union"
            # Not a struct or enum
            push!(defns, """
            #[derive(Serialize, Deserialize, Debug, Clone)]
            #[serde(rename_all = "camelCase")]
            pub struct $(makerustname(type))(pub $out);
            """)
        end
    end
    return out
end

typeheaders = """
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::patterns::*;
"""

extraheaders = """
use crate::bsky::types::*;
"""

lexicons = [
    "app.bsky.feed.getPosts",
    "app.bsky.feed.getFeed",
    "app.bsky.feed.getPostThread",
    "app.bsky.actor.getProfile",
    "com.atproto.repo.deleteRecord",
    "com.atproto.repo.createRecord",
    "app.bsky.feed.like",
    "app.bsky.feed.post"
]
defns = TypeDefs(Set(), Dict(), Dict(), [], [], [])
for type in lexicons
    lexicontypefor(defns, type, type, getlexicon(type))
end

modpath = joinpath(@__DIR__, "../src/bsky")
mkpath(modpath)

write(joinpath(modpath, "types.rs"), """
$typeheaders
$(join(defns.definitions, "\n"))
""")

write(joinpath(modpath, "endpoints.rs"), """
$typeheaders
$extraheaders
$(join(defns.endpointdefinitions, "\n"))
""")

write(joinpath(modpath, "records.rs"), """
$typeheaders
$extraheaders
$(join(defns.recorddefinitions, "\n"))

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "\$type")]
pub enum Record {
$(join(["    #[serde(rename = \"$key\")]\n    $val($val)," for (key, val) in defns.records], "\n"))
    #[serde(untagged)]
    Unknown(Value)
}
""")
