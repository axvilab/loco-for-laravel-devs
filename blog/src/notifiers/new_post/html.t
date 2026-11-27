{#- Notifier templates can't extend the mailers' shared `base.t`
    (`EmailContent::from_template` takes one directory), so the layout is here.
    Mail templates are `.t` files: Tera does NOT autoescape them (only
    .html/.htm/.xml). Every interpolated value must be escaped explicitly. -#}
<!DOCTYPE html>
<html>
<head>
    <title>{{ title | escape }}</title>
    <style>
        body { font-family: Arial, sans-serif; line-height: 1.6; color: #333; }
        .container { max-width: 600px; margin: 0 auto; padding: 20px; }
        .footer { margin-top: 40px; padding-top: 20px; border-top: 1px solid #eee; color: #666; font-size: 12px; }
    </style>
</head>
<body>
    <div class="container">
        <h1>{{ title | escape }}</h1>
        {% if reading_minutes %}<p><em>{{ reading_minutes }} min read</em></p>{% endif %}
        <p>{{ excerpt | escape }}</p>
        <p><a href="{{ url | escape }}">Read the post &rarr;</a></p>
        <div class="footer">
            You get this because you subscribed to Loco Blog.
            <a href="{{ unsubscribe_url | escape }}">Unsubscribe</a>.
        </div>
    </div>
</body>
</html>
