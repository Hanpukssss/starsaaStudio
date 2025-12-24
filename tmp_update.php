<?php
require __DIR__.'/vendor/autoload.php';
$app = require __DIR__.'/bootstrap/app.php';
$app->make('Illuminate\Contracts\Console\Kernel')->bootstrap();
$updated = DB::table('photo_packages')->update(['is_active' => 1]);
var_dump($updated);
var_dump(DB::table('photo_packages')->pluck('is_active')->toArray());
