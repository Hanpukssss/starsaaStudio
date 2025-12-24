<?php
require __DIR__.'/vendor/autoload.php';
$app = require __DIR__.'/bootstrap/app.php';
$app->make('Illuminate\Contracts\Console\Kernel')->bootstrap();
var_dump(Schema::hasTable('photo_packages'));
var_dump(DB::table('photo_packages')->count());
var_dump(App\Models\PhotoPackage::all()->toArray());
