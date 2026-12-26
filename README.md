# aht

It's another hypertext format to describe GUI for native application.

The components build on plane rectangular coordinates.

## Usage

Use `Element` or `Page` to parse.

single mark format
```
<aht>
    <`head>
        <`title>
    <^body>
        <`inp name="" value="" readonly required>input
        <button href="" class=a>button
        <|2 area class="" id="b">
</>
var a=add(1, 2);
print(a);
```
 
* "head" element is a collection of metadata for the document.There is only one "head" element in conforming documents.

* "body" element is grid/coordinates layout. There is only one "body" element in conforming documents.

set "column" attribute and "row" attribute with number or points or segments, child elements can be located in body.

* "area" element is grid/coordinates layout. it has "class","id","width","height","column","row"... attributes.

"class" attribute value has a set of space-separated tokens representing the various classes that the element belongs to.

"id" attribute value must be unique in all emelemts.

"width" attribute is horizontal dimension.

"height" attribute is vertical dimension.

set "column" attribute and "row" attribute with number or points or segments, child elements can be located in body.

* "pt" element represents a plain text.

* "inp" element represents input.

* "button" element represents a button.

* "video" element represents video.
