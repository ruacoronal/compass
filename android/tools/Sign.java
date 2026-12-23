import com.android.apksig.ApkSigner;
import com.android.apksig.ApkVerifier;
import java.io.*;
import java.security.*;
import java.security.cert.X509Certificate;
import java.util.List;

/** apksigner'in yaptigi is: hizala, imzala, dogrula. */
public class Sign {
    public static void main(String[] a) throws Exception {
        char[] pw = System.getenv().getOrDefault("COMPASS_KEY_PASS", "android").toCharArray();
        KeyStore ks = KeyStore.getInstance("PKCS12");
        try (InputStream in = new FileInputStream(a[0])) { ks.load(in, pw); }
        ApkSigner.SignerConfig c = new ApkSigner.SignerConfig.Builder("pusula", (PrivateKey) ks.getKey("pusula", pw), List.of((X509Certificate) ks.getCertificate("pusula"))).build();
        new ApkSigner.Builder(List.of(c)).setInputApk(new File(a[1])).setOutputApk(new File(a[2])).setMinSdkVersion(26).build().sign();
        ApkVerifier.Result r = new ApkVerifier.Builder(new File(a[2])).build().verify();
        if (!r.isVerified()) { r.getErrors().forEach(System.err::println); System.exit(1); }
        System.out.println("imza dogrulandi: v2=" + r.isVerifiedUsingV2Scheme() + " v3=" + r.isVerifiedUsingV3Scheme());
    }
}
